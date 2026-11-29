// Which specs a run executes, and the regression assets' results read back from Playwright's JSON report.

export type Mode = 'check' | 'round';

/**
 * The spec files of a `task check:ui` run and of a `task ui:round` run. A round runs the regression
 * assets too (L1 and `l2-findings`), so its report can say whether the last change set held (UXF-026).
 */
export function specPattern(mode: Mode): RegExp {
  return mode === 'round'
    ? /(l1-.*|l2-layout|l2-findings|l3-screen-only|round-shots)\.spec\.ts$/
    : /(l1-.*|l2-layout|l2-findings|l3-screen-only)\.spec\.ts$/;
}

export interface AssetResult {
  file: string;
  title: string;
  ok: boolean;
}

interface Suite {
  title?: string;
  file?: string;
  specs?: { title: string; tests?: { status?: string }[] }[];
  suites?: Suite[];
}

const ASSET_FILE = /^(l1-.*|l2-findings)\.spec\.ts$/;

/** Every test of a regression-asset spec (`l1-*`, `l2-findings`) in a Playwright JSON report, in report order. */
export function assetResults(report: unknown): AssetResult[] {
  const out: AssetResult[] = [];
  const walk = (s: Suite, file: string, path: string[]) => {
    for (const spec of s.specs ?? [])
      out.push({ file, title: [...path, spec.title].join(' › '), ok: (spec.tests ?? []).every((t) => t.status === 'expected') });
    for (const child of s.suites ?? []) walk(child, file, [...path, child.title ?? '']);
  };
  for (const top of (report as { suites?: Suite[] } | null)?.suites ?? []) {
    const file = (top.file ?? '').split('/').pop() ?? '';
    if (ASSET_FILE.test(file)) walk(top, file, []);
  }
  return out;
}

/** Every test of a Playwright JSON report with its duration (the sum over its results), slowest first. */
export function testDurations(report: unknown): { title: string; ms: number }[] {
  const out: { title: string; ms: number }[] = [];
  type S = { title?: string; specs?: { title: string; file?: string; tests?: { results?: { duration?: number }[] }[] }[]; suites?: S[] };
  const walk = (s: S, path: string[]) => {
    for (const spec of s.specs ?? [])
      out.push({ title: [...path, spec.title].filter(Boolean).join(" › "), ms: (spec.tests ?? []).flatMap((t) => t.results ?? []).reduce((a, r) => a + (r.duration ?? 0), 0) });
    for (const c of s.suites ?? []) walk(c, [...path, c.title ?? ""]);
  };
  for (const top of (report as { suites?: S[] } | null)?.suites ?? []) walk(top, []);
  return out.sort((a, b) => b.ms - a.ms);
}

/** The tests of each spec file of a Playwright JSON report and their summed duration, slowest file first. */
export function fileDurations(report: unknown): { file: string; tests: number; ms: number }[] {
  const by = new Map<string, { file: string; tests: number; ms: number }>();
  for (const top of (report as { suites?: { file?: string }[] } | null)?.suites ?? []) {
    const file = (top.file ?? '').split('/').pop() ?? '';
    const rows = testDurations({ suites: [top] });
    const f = by.get(file) ?? { file, tests: 0, ms: 0 };
    f.tests += rows.length;
    f.ms += rows.reduce((a, r) => a + r.ms, 0);
    by.set(file, f);
  }
  return [...by.values()].sort((a, b) => b.ms - a.ms);
}
