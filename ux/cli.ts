// node cli.ts <command>: scenarios | ratchet [--update] [--decision <id>] [--out <dir>] | round [--round R-nn] | findings | slowest [--out <dir>] | work [--out <dir>]

import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { adapter } from './adapter.ts';
import { findingProblems, loadFindings } from './core/findings.ts';
import { compare, update, type Baseline, type Tolerance } from './core/ratchet.ts';
import { readResults, toMeasured } from './core/results.ts';
import { pageDrift, syncPages } from './core/scenarios.ts';
import { sitemapPaths } from './core/site.ts';
import { nextRound, writeRound } from './core/round.ts';
import { fileDurations, testDurations } from './core/specs.ts';
import { readWork, workMeasured } from './core/work.ts';

const UX = import.meta.dirname;
const REPO = resolve(UX, '..');
const SITE = resolve(UX, adapter.site.buildDir);
const BASELINE = join(UX, adapter.dirs.baseline);
// instructions: the step's count moved by up to 2.0 % between runs of one tree on one host at load 20 to 38 (AGENTS.md § Documents).
const TOLERANCES: Record<string, Tolerance> = { counts: 0, steps: '5%', layout_shift: 0.01, instructions: '5%' };
const ABOUT =
  'cloudspec documentation site (website/) ratchet, ui-iteration-loop § 6. Lower is better. Page scenarios: sums over the gating viewports 1440x900 and 1280x800 × light and dark; layout.scroll_containers counts the elements that scroll on their own other than code blocks, in the page and its frames; layout.scroll_containers_allowed counts those code blocks; layout.frame_overflow the frames whose document is larger than their box; layout_shift.after_ready is the max of the shifts after load and fonts; network.requests and network.bytes are what the page and its frames load (resource timing, a copy from the cache counted as the server sent it), summed over the loads in light and dark. Scenario step: work.instructions, the instructions the processes of the test step retire in user space (perf stat, test-step.sh), held within its tolerance both ways and skipped on a host without a counter. Task scenarios: the screen-only user at 1440x900 light. Update with `task ui:ratchet -- --update [--decision <id>]`.';

const args = process.argv.slice(2);
const cmd = args[0];
const flag = (n: string) => args.includes(n);
const opt = (n: string) => {
  const i = args.indexOf(n);
  return i >= 0 ? args[i + 1] : undefined;
};

/** The baseline on `main`: the remote-tracking `origin/main` first (CI fetches only that), then a local `main`. */
function mainBaseline(): Baseline | null {
  const rel = join('ux', adapter.dirs.baseline);
  for (const ref of ['origin/main', 'main']) {
    try {
      return JSON.parse(execFileSync('git', ['show', `${ref}:${rel}`], { cwd: REPO, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }));
    } catch {
      continue;
    }
  }
  return null;
}

function ratchet(): number {
  const out = resolve(UX, opt('--out') ?? '.out/check');
  const results = readResults(out);
  if (results.length === 0) {
    console.error(`ratchet: no results in ${out}; run the L2 and L3 specs first`);
    return 1;
  }
  const work = workMeasured(readWork(out));
  console.log('ratchet: ' + work.line);
  const measured = { ...toMeasured(results), ...work.measured };
  const current: Baseline | null = existsSync(BASELINE) ? JSON.parse(readFileSync(BASELINE, 'utf8')) : null;
  if (flag('--update')) {
    const { baseline, refused } = update(current, measured, TOLERANCES, ABOUT, opt('--decision'), work.uncounted);
    if (refused.length) {
      for (const r of refused) console.error('ratchet: refused: ' + r);
      return 1;
    }
    writeFileSync(BASELINE, JSON.stringify(baseline, null, 2) + '\n');
    console.log(`ratchet: wrote ${BASELINE}`);
    return 0;
  }
  if (!current) {
    console.error('ratchet: no ux/baseline.json; run with --update to record the first baseline');
    return 1;
  }
  const main = mainBaseline();
  const r = compare(current, measured, main, work.uncounted);
  console.log(`ratchet: ${Object.keys(current.scenarios).length} scenarios; main baseline ${main ? 'compared' : 'absent (first baseline)'}`);
  for (const p of r.problems) console.error('ratchet: ' + p);
  if (r.problems.length) return 1;
  console.log('ratchet: no value worse, no improvement left untaken');
  return 0;
}

function scenarios(): number {
  const paths = sitemapPaths(SITE, adapter.site.sitemap);
  const dir = join(UX, adapter.dirs.scenarios);
  for (const w of syncPages(dir, paths, adapter.site.basePath)) console.log('scenarios: wrote ' + w);
  const { stale } = pageDrift(dir, paths);
  for (const s of stale) console.error('scenarios: stale page scenario (not in the sitemap): ' + s);
  return stale.length ? 1 : 0;
}

function findings(): number {
  const p = findingProblems(loadFindings(join(UX, adapter.dirs.findings)), REPO);
  for (const x of p) console.error('findings: ' + x);
  return p.length ? 1 : 0;
}

function round(): number {
  const roundsDir = join(UX, adapter.dirs.rounds);
  const id = opt('--round') ?? nextRound(roundsDir);
  const dir = join(roundsDir, id);
  const out = join(UX, '.out/round');
  const env = { ...process.env, UX_MODE: 'round', UX_OUT: '.out/round', UX_ROUND_DIR: dir };
  const pw = spawnSync('npx', ['playwright', 'test', '--workers=4'], { cwd: UX, env, stdio: 'inherit' });
  console.log(`round: playwright exit ${pw.status} (gate failures are reported, not fatal here)`);
  writeRound({ adapter, ux: UX, repo: REPO, id, dir, out, baselineFile: BASELINE });
  console.log(`round: wrote ${dir}/report.md, round.json, shots/ and ${roundsDir}/trend.md`);
  return 0;
}

/** The ten slowest tests of the last check run and the time per spec file, from Playwright's JSON report. */
function slowest(): number {
  const file = resolve(UX, opt('--out') ?? '.out/check', 'playwright.json');
  if (!existsSync(file)) {
    console.error(`slowest: no report at ${file}`);
    return 1;
  }
  const report = JSON.parse(readFileSync(file, 'utf8'));
  console.log('ten slowest tests:');
  for (const r of testDurations(report).slice(0, 10)) console.log(`  ${(r.ms / 1000).toFixed(1)} s  ${r.title}`);
  console.log('time per spec file (summed over its tests):');
  for (const f of fileDurations(report)) console.log(`  ${(f.ms / 1000).toFixed(1)} s  ${f.tests} tests  ${f.file}`);
  return 0;
}

/** The work of the last check run: the instructions of its test step, and the requests and bytes its pages loaded, in total and for the ten heaviest pages. */
function work(): number {
  const out = resolve(UX, opt('--out') ?? '.out/check');
  console.log('work: ' + workMeasured(readWork(out)).line);
  const pages = new Map<string, { requests: number; bytes: number }>();
  for (const r of readResults(out)) {
    if (r.kind !== 'page' || !r.network) continue;
    const p = pages.get(r.path) ?? { requests: 0, bytes: 0 };
    p.requests += r.network.requests;
    p.bytes += r.network.bytes;
    pages.set(r.path, p);
  }
  const all = [...pages.values()].reduce((a, p) => ({ requests: a.requests + p.requests, bytes: a.bytes + p.bytes }), { requests: 0, bytes: 0 });
  console.log(`work: ${all.requests} requests and ${all.bytes} bytes on ${pages.size} pages (each page in every theme)`);
  const heaviest = [...pages.entries()].sort((a, b) => b[1].bytes - a[1].bytes || a[0].localeCompare(b[0])).slice(0, 10);
  for (const [path, p] of heaviest) console.log(`  ${p.bytes} bytes  ${p.requests} requests  ${path}`);
  return 0;
}

const commands: Record<string, () => number> = { ratchet, scenarios, findings, round, slowest, work };
if (!cmd || !commands[cmd]) {
  console.error('usage: node cli.ts scenarios | ratchet [--update] [--decision <id>] [--out <dir>] | findings | round [--round R-nn] | slowest [--out <dir>] | work [--out <dir>]');
  process.exit(2);
}
process.exit(commands[cmd]());
