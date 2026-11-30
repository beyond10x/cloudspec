// The work count of the check's test step (test-step.sh): the instructions its processes retire, as
// the kernel's performance counters count them where the host has one, and the requests and bytes
// each page loads, read from the browser. Locally the step is bounded by this count, which the
// ratchet holds, and by the hang guard; in CI by its wall time. The defaults here and in
// test-step.sh are the same numbers.

import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import type { Measured } from './ratchet.ts';

/** Where the ratchet holds the instructions of the step: one count for the whole step. */
export const INSTRUCTIONS = { scenario: 'step', key: 'work.instructions' } as const;
const INSTRUCTIONS_ID = `${INSTRUCTIONS.scenario} ${INSTRUCTIONS.key}`;

/** The wall budget of the step in CI, in seconds (UX_STEP_BUDGET_S). */
export const CI_BUDGET_S = 120;
/** The hang guard of the step, in seconds (UX_HANG_S): well above a normal run, it ends a stuck one. */
export const HANG_S = 480;

type Env = Record<string, string | undefined>;

export function inCI(env: Env): boolean {
  return env.CI === 'true' || env.CI === '1';
}

const seconds = (v: string | undefined, d: number) => {
  const n = Number(v);
  return v !== undefined && Number.isFinite(n) && n > 0 ? n : d;
};

/** Playwright's bound of a check run: the wall budget in CI, the hang guard elsewhere. */
export function globalTimeoutMs(env: Env): number {
  return Math.round((inCI(env) ? seconds(env.UX_STEP_BUDGET_S, CI_BUDGET_S) : seconds(env.UX_HANG_S, HANG_S)) * 1000);
}

export interface Network {
  requests: number;
  bytes: number;
}

/**
 * An init script for a page whose network is counted: room for every resource in the browser's
 * timeline (the default keeps 250 per document).
 */
export const NETWORK_INIT = 'performance.setResourceTimingBufferSize(10000);';

/**
 * The requests a page sent and the bytes of their bodies, its frames included, from the browser's
 * resource timing: the document, then every resource of it and of its frames. A copy from the
 * browser's cache counts with the bytes of its body as the server sent them (decodedBodySize), so a
 * page counts the same whatever its worker loaded before it. A speculative prefetch (`<link
 * rel="prefetch">`, which the site adds for the links in view once the page is idle) is left out:
 * whether it is sent before the count is read depends on the speed of the host, and what it fetches
 * is counted on the page that uses it.
 */
export async function pageNetwork(page: Page): Promise<Network> {
  const total: Network = { requests: 0, bytes: 0 };
  for (const frame of page.frames()) {
    // Each document counts its own load (its navigation entry): the entry of a frame in the timeline
    // of its parent has no body size.
    const n = await frame.evaluate(() => {
      const prefetch = new Set([...document.querySelectorAll<HTMLLinkElement>('link[rel~="prefetch"]')].map((l) => l.href));
      const resources = (performance.getEntriesByType('resource') as PerformanceResourceTiming[]).filter((e) => e.initiatorType !== 'iframe');
      const entries = [...(performance.getEntriesByType('navigation') as PerformanceResourceTiming[]), ...resources];
      let requests = 0;
      let bytes = 0;
      for (const e of entries) {
        // The prefetch itself, not the script of the page that has the same address.
        if (e.initiatorType === 'link' && prefetch.has(e.name)) continue;
        requests += 1;
        bytes += e.decodedBodySize;
      }
      return { requests, bytes };
    });
    total.requests += n.requests;
    total.bytes += n.bytes;
  }
  return total;
}

/** The count of `perf stat -x,` output: the first field of its first line that is no comment, or null. */
export function parsePerf(csv: string): number | null {
  const line = csv.split('\n').find((l) => l.trim() && !l.startsWith('#'));
  if (!line) return null;
  const field = line.split(',')[0];
  return /^\d+$/.test(field) && Number(field) > 0 ? Number(field) : null;
}

/** What test-step.sh writes to <out>/work/work.json. */
export interface Work {
  instructions: number | null;
  reason?: string | null;
  wall_s?: number;
  ci?: boolean;
}

export function readWork(outDir: string): Work | null {
  const file = join(outDir, 'work', 'work.json');
  return existsSync(file) ? (JSON.parse(readFileSync(file, 'utf8')) as Work) : null;
}

/**
 * The step's instruction count as values of the ratchet, or, from a run that did not count them,
 * the key the ratchet skips, and a line that says which.
 */
export function workMeasured(w: Work | null): { measured: Measured; uncounted: string[]; line: string } {
  if (w && typeof w.instructions === 'number')
    return { measured: { [INSTRUCTIONS.scenario]: { [INSTRUCTIONS.key]: w.instructions } }, uncounted: [], line: `${w.instructions} instructions retired` };
  return {
    measured: {},
    uncounted: [INSTRUCTIONS_ID],
    line: `instructions not counted: ${w ? (w.reason ?? 'no count') : 'no work count of the test step (test-step.sh)'}; ${INSTRUCTIONS_ID} skipped`,
  };
}
