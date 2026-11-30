// The ratchet of SKILL.md § 6. Every value is lower-is-better.

export type Tolerance = number | `${number}%`;

export interface Entry {
  value: number;
  tolerance: Tolerance;
  decision?: string;
}

export interface Baseline {
  about: string;
  scenarios: Record<string, Record<string, Entry>>;
  tolerances: Record<string, Tolerance>;
}

export type Measured = Record<string, Record<string, number>>;

/**
 * A value that moves from run to run of the same tree (the instructions a step retires): it is held
 * within its tolerance both ways, so only an improvement beyond it must be taken, and --update keeps
 * the recorded value while a run stays within it.
 */
export function noisy(key: string): boolean {
  return key.startsWith('work.instructions');
}

/** Tolerance class of a metric key. */
export function toleranceFor(key: string, tolerances: Record<string, Tolerance>): Tolerance {
  if (noisy(key)) return tolerances.instructions ?? '5%';
  if (key.startsWith('layout_shift')) return tolerances.layout_shift ?? 0.01;
  if (key.endsWith('steps')) return tolerances.steps ?? '5%';
  return tolerances.counts ?? 0;
}

export function allowance(base: number, t: Tolerance): number {
  return typeof t === 'number' ? t : (base * parseFloat(t)) / 100;
}

const fmt = (n: number) => String(Math.round(n * 10000) / 10000);

export interface RatchetReport {
  problems: string[];
  improved: string[];
  worse: string[];
  /** Values of the baseline this run did not count (`uncounted`), skipped. */
  skipped: string[];
}

/**
 * The measured values against the baseline. `uncounted` names values (`<scenario> <key>`) the run
 * could not count, such as the instructions on a host without a counter: their absence is skipped,
 * not a missing value.
 */
export function compare(base: Baseline, measured: Measured, main: Baseline | null, uncounted: string[] = []): RatchetReport {
  const problems: string[] = [];
  const improved: string[] = [];
  const worse: string[] = [];
  const skipped: string[] = [];
  for (const [sc, keys] of Object.entries(base.scenarios)) {
    for (const [k, e] of Object.entries(keys)) {
      const id = `${sc} ${k}`;
      const m = measured[sc]?.[k];
      if ((m === undefined || Number.isNaN(m)) && uncounted.includes(id)) {
        skipped.push(id);
        continue;
      }
      if (m === undefined || Number.isNaN(m)) {
        problems.push(`missing value: ${id} (baseline ${fmt(e.value)})`);
        continue;
      }
      const tol = allowance(e.value, e.tolerance);
      if (m > e.value + tol) {
        worse.push(id);
        problems.push(`worse: ${id} ${fmt(m)} > baseline ${fmt(e.value)} + ${fmt(tol)}`);
      } else if (noisy(k) ? m < e.value - tol : m < e.value - (typeof e.tolerance === 'number' ? e.tolerance : 0) && m < e.value) {
        improved.push(id);
        problems.push(`improvement not taken: ${id} ${fmt(m)} < baseline ${fmt(e.value)}; run the ratchet with --update in this merge`);
      }
    }
  }
  for (const [sc, keys] of Object.entries(measured))
    for (const k of Object.keys(keys))
      if (base.scenarios[sc]?.[k] === undefined) problems.push(`missing value: ${sc} ${k} measured but not in the baseline; run --update`);
  if (main) {
    for (const [sc, keys] of Object.entries(base.scenarios)) {
      for (const [k, e] of Object.entries(keys)) {
        const was = main.scenarios[sc]?.[k];
        if (!was) continue;
        if (e.value > was.value + allowance(was.value, was.tolerance) && !e.decision)
          problems.push(`baseline made worse without a decision id: ${sc} ${k} ${fmt(was.value)} on main -> ${fmt(e.value)}`);
      }
    }
  }
  return { problems, improved, worse, skipped };
}

/**
 * The measured values as the new baseline. A value worse than before needs a decision id. A noisy
 * value within its tolerance keeps the recorded one, and a value of `uncounted` that this run did
 * not count keeps its entry.
 */
export function update(
  base: Baseline | null,
  measured: Measured,
  tolerances: Record<string, Tolerance>,
  about: string,
  decision?: string,
  uncounted: string[] = [],
): { baseline: Baseline; refused: string[] } {
  const refused: string[] = [];
  const entries: Baseline['scenarios'] = {};
  for (const sc of Object.keys(measured)) {
    entries[sc] = {};
    for (const k of Object.keys(measured[sc])) {
      const v = measured[sc][k];
      const tolerance = toleranceFor(k, tolerances);
      const old = base?.scenarios[sc]?.[k];
      const entry: Entry = { value: v, tolerance };
      if (old && v > old.value + allowance(old.value, old.tolerance)) {
        if (!decision) refused.push(`${sc} ${k}: ${fmt(old.value)} -> ${fmt(v)} is worse; pass --decision <id>`);
        else entry.decision = decision;
      } else if (old && noisy(k) && v >= old.value - allowance(old.value, old.tolerance)) {
        entry.value = old.value;
        if (old.decision) entry.decision = old.decision;
      } else if (old?.decision && v >= old.value) entry.decision = old.decision;
      entries[sc][k] = entry;
    }
  }
  for (const id of uncounted) {
    const [sc, k] = id.split(' ');
    const old = base?.scenarios[sc]?.[k];
    if (old && entries[sc]?.[k] === undefined) (entries[sc] ??= {})[k] = { ...old, tolerance: toleranceFor(k, tolerances) };
  }
  const scenarios: Baseline['scenarios'] = {};
  for (const sc of Object.keys(entries).sort())
    scenarios[sc] = Object.fromEntries(Object.keys(entries[sc]).sort().map((k) => [k, entries[sc][k]]));
  return { baseline: { about, scenarios, tolerances }, refused };
}
