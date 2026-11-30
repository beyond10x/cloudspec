// L2 layout contract: every sitemap page × theme, measured at every viewport. Hard gates 1, 2 and 5 at
// the gating viewports; the measured-only viewports (round mode) are recorded and never fail.
//
// One test per page and theme: the page loads once, every iframe in it is loaded and sized, axe runs
// once (at the first gating viewport, where it checks the frames too; in the first theme every rule of
// the tags, in the other themes only the rules of colour, since a theme changes colours and not the
// document) and the keyboard walk once on each page
// the adapter lists for it (first gating viewport, first theme); then the viewport is resized through the gating (and in
// a round the measured) sizes and each one is measured and written as its own unit. Gate 1 of this
// site counts a scroll container inside a frame, and a frame whose document is larger than its box,
// like one in the page.
//
// The regression assets of findings that read a page of L2 (l2-findings.ts) run here, after the L2 test
// of their page and theme, in one describe of mode default named by the path: they read the page L2
// loaded and measured, so a page loads once per theme in a run. The other finding tests follow the L2
// tests (`registerFindings`).
//
// Waits follow the page, not the clock, except the one that defines a measurement: the layout shifts
// after ready are read once the page has stood for settleMs, and on a page without frames axe runs
// within that time. After a resize the test waits for the page to draw frames (the site fits its
// layout in animation frames), and each size is measured in one call into the page.

import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import { adapter } from '../adapter.ts';
import { afterFrames, frameOverflows, keyboardWalk, loadFrames, measureAtSize, readShift, runAxe, whenReady } from '../core/layout.ts';
import { waiverFor } from '../core/findings.ts';
import { writeResult, type AxeRule, type Failure, type PageResult } from '../core/results.ts';
import { pageDrift } from '../core/scenarios.ts';
import { pageNetwork } from '../core/work.ts';
import { sitemapPaths } from '../core/site.ts';
import type { Scenario } from '../core/types.ts';
import { FINDINGS, OUT, ROUND_MODE, SCENARIOS, SITE_ROOT, UX, base, expect, test, type Tabs } from './env.ts';
import { adopt, readsAfterL2, registerAfterL2, registerFindings, release } from './l2-findings.ts';

const clean = (s: string) => s.replace(/[|,]/g, ' ');

test('every sitemap page has a page scenario, and every page scenario is in the sitemap', () => {
  const drift = pageDrift(join(UX, adapter.dirs.scenarios), sitemapPaths(SITE_ROOT, adapter.site.sitemap));
  expect(drift, 'run `task ui:scenarios` to add page scenarios; remove stale ones by hand').toEqual({ missing: [], stale: [] });
});

// The rules a theme can change the answer of: the rules of axe's category cat.color within the tags
// of the adapter (axe-core 4.14: contrast, and links told apart from text by colour alone).
const colourRules = ['color-contrast', 'link-in-text-block'];

const viewports = [
  ...adapter.viewports.gating.map((v) => ({ ...v, gating: true })),
  ...(ROUND_MODE ? adapter.viewports.measured.map((v) => ({ ...v, gating: false })) : []),
];

/** L2's test of the page of `sc` in `theme`, in the worker's page of the theme: the page it loaded and measured. */
async function l2(tabs: Tabs, sc: Scenario, theme: string): Promise<Page> {
  const path = sc.page!.path;
  const first = viewports[0];
  const timing: Record<string, number> = {};
  let t = Date.now();
  const lap = (name: string) => {
    const now = Date.now();
    timing[name] = (timing[name] ?? 0) + now - t;
    t = now;
  };
  // The worker's page of this theme (reduced motion, layout shifts recorded), at the first size.
  const page = await tabs.at(theme, { width: first.width, height: first.height });
  const url = base() + path;
  const resp = await page.goto(url, { waitUntil: 'load' });
  expect(resp?.status(), `${path} is served`).toBe(200);
  // Hydrated, fonts in, two frames drawn: ready. The shifts after it are read once the page has stood for settleMs.
  const loaded = await whenReady(page, adapter.ready, adapter.themeAttribute);
  const ready = loaded.ready;
  const themeApplied = loaded.attr === theme;
  expect(themeApplied, `${adapter.themeAttribute}=${theme} applied`).toBe(true);
  const axeOnly = theme === adapter.themes[0] ? { tags: adapter.axeTags } : { rules: colourRules };
  const axeOpts = { excludeFrames: adapter.axeSkipFramesOn.includes(path) };
  // A page without frames has nothing more to load: axe reads it while it stands, and the shifts
  // are read after axe or after settleMs, whichever ends later (axe moves nothing). On a page with
  // frames the shifts are read first, since loading the frames moves the page.
  const framed = loaded.frames > 0;
  lap("load");
  let violations = framed ? null : await runAxe(page, axeOnly, axeOpts);
  lap("axe");
  const shift = await readShift(page, ready, adapter.settleMs);
  lap("load");
  if (framed) await loadFrames(page);
  lap("frames");
  // What the page and its frames loaded, read before the keyboard walk, which may load it again.
  const network = await pageNetwork(page);
  lap("network");

  violations ??= await runAxe(page, axeOnly, axeOpts);
  const rules: AxeRule[] = violations.map((v) => ({
    id: v.id,
    impact: v.impact ?? 'unknown',
    nodes: v.nodes.length,
    help: v.help,
    targets: v.nodes.slice(0, 5).map((n) => n.target.join(' ')),
  }));
  const counts: Record<string, number> = {};
  for (const r of rules) counts[r.impact] = (counts[r.impact] ?? 0) + r.nodes;
  lap("axe");

  let keyboard = null;
  if (theme === adapter.themes[0] && adapter.keyboard.pages.includes(path)) {
    const targets = adapter.keyboard.mustReach.map((n) => {
      const a = adapter.alwaysVisible.find((x) => x.name === n);
      if (!a) throw new Error(`keyboard target ${n} is not an always-visible element`);
      return { name: n, locate: a.locate };
    });
    // The walk reads the page as loaded and leaves it where the skip link scrolled it: back to the
    // top. A page the walk had to load again loads its frames again.
    let loads = 0;
    const onLoad = () => void loads++;
    page.on('load', onLoad);
    keyboard = await keyboardWalk(page, url, adapter.keyboard.skipLink, targets, adapter.keyboard.maxTabs, adapter.keyboard.ready);
    page.off('load', onLoad);
    if (loads) await loadFrames(page);
    else await page.evaluate(() => window.scrollTo(0, 0));
  }
  lap("keyboard");

  const gateFailures: string[] = [];
  for (const vp of viewports) {
    const isFirst = vp === first;
    // Resized, the page fits its layout in the frames it draws next; a page with frames loads them again.
    if (!isFirst) await page.setViewportSize({ width: vp.width, height: vp.height });
    if (!isFirst && framed) {
      await afterFrames(page);
      await loadFrames(page, 100);
    }
    lap("resize");
    // The overflow, then the always-visible items at the top and at the bottom: one call into the page.
    const { overflow, top, bottom } = await measureAtSize(page, adapter.scrollContainersAllowed, adapter.alwaysVisible, path, 3, !isFirst && !framed ? 4 : 0);
    lap("measure");

    const k = (gate: number, detail: string) => `gate${gate}|${path}|${vp.name}|${theme}|${clean(detail)}`;
    const failures: Failure[] = [];
    const fail = (gate: Failure['gate'], detail: string) => {
      const key = k(gate, detail);
      if (!failures.some((f) => f.key === key)) failures.push({ gate, key, detail, waivedBy: waiverFor(FINDINGS, key) });
    };
    if (overflow.docScroll > 0) fail(1, 'page-scroll');
    for (const o of overflow.overflow) fail(1, `overflow:${o.desc}`);
    for (const c of overflow.scrollContainers) if (!c.allowed) fail(1, `scroll-${c.axis}:${c.in === 'page' ? '' : c.in + ' '}${c.desc}`);
    for (const f of overflow.frames) if (frameOverflows(f)) fail(1, `frame-overflow:${f.src}`);
    for (const [state, list] of [['top', top], ['bottom', bottom]] as const)
      for (const v of list) if (v.status !== 'ok' && v.status !== 'n/a') fail(2, `${v.name}:${v.status}${v.status === 'missing' ? '' : '@' + state}`);
    if (isFirst) for (const r of rules) if (r.impact === 'serious' || r.impact === 'critical') fail(5, `axe:${r.id}`);
    if (isFirst && keyboard) {
      if (!keyboard.skipLinkFirst) fail(5, 'keyboard:skip-link-first');
      else if (!keyboard.skipMovesFocus) fail(5, 'keyboard:skip-link-moves-focus');
      for (const [n, ok] of Object.entries(keyboard.reached)) if (!ok) fail(5, `keyboard:tab-reaches-${n}`);
    }

    let shot: string | undefined;
    if (ROUND_MODE && failures.length) {
      const dir = join(OUT, 'shots-all');
      mkdirSync(dir, { recursive: true });
      shot = join(dir, `fail-${sc.name}-${vp.name}-${theme}.jpg`);
      await page.screenshot({ path: shot, type: 'jpeg', quality: 70, scale: 'css' });
    }

    const result: PageResult = {
      kind: 'page',
      scenario: sc.name,
      path,
      viewport: vp.name,
      theme,
      gating: vp.gating,
      themeApplied,
      overflow,
      visible: { top, bottom },
      axe: isFirst ? { counts, rules } : { counts: {}, rules: [] },
      axeRan: isFirst,
      keyboard: isFirst ? keyboard : null,
      shift,
      failures,
      shot,
      timing: { ...timing },
      network: isFirst ? network : undefined,
    };
    writeResult(OUT, result);
    for (const f of failures.filter((f) => f.waivedBy)) test.info().annotations.push({ type: 'waived', description: `${f.key} by ${f.waivedBy}` });
    if (vp.gating) gateFailures.push(...failures.filter((f) => !f.waivedBy).map((f) => f.key));
  }
  expect(gateFailures, 'hard gate failures not waived by an open finding').toEqual([]);
  return page;
}

// One test per page and theme. The finding tests that read a page of L2 (l2-findings.ts) follow the
// L2 test of their page and theme in one describe of mode default, on the page that test left.
for (const sc of SCENARIOS.filter((s) => s.page)) {
  const path = sc.page!.path;
  const tests = (hosted: boolean) => {
    for (const theme of adapter.themes) {
      test(`L2 ${sc.name} ${theme}`, async ({ tabs }) => {
        const page = await l2(tabs, sc, theme);
        if (hosted) await adopt(tabs, path, theme, page);
      });
      if (hosted) registerAfterL2(path, theme, viewports[viewports.length - 1]);
    }
  };
  if (readsAfterL2(path))
    test.describe(path, () => {
      test.describe.configure({ mode: 'default' });
      test.afterAll(release);
      tests(true);
    });
  else tests(false);
}

registerFindings();
