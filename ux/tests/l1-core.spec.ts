// L1: the core's functions, the findings rule of § 5, and break-tests proving each layout check can fail.

import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import { adapter } from '../adapter.ts';
import { findingProblems, glob, parseFinding, waiverFor } from '../core/findings.ts';
import { checkAlwaysVisible, frameOverflows, keyboardWalk, loadFrames, measureOverflow, runAxe, whenReady } from '../core/layout.ts';
import { compare, toleranceFor, update, type Baseline } from '../core/ratchet.ts';
import { atTruth, runScreenOnly, score, wordMatches } from '../core/screen-only.ts';
import { resolveFile } from '../core/site.ts';
import { assetResults, fileDurations, specPattern, testDurations } from '../core/specs.ts';
import { gateCounts, toMeasured, type Result } from '../core/results.ts';
import { changedFiles, scrollContainerPages, scrollContainerLines } from '../core/round.ts';
import { INSTRUCTIONS, globalTimeoutMs, pageNetwork, parsePerf, workMeasured } from '../core/work.ts';
import { FINDINGS, OUT, REPO, SITE_ROOT, UX, base, expect, test } from './env.ts';

test.describe('core', () => {
  test('the core imports nothing from the adapter or the UI', () => {
    for (const f of readdirSync(join(UX, 'core'))) {
      const src = readFileSync(join(UX, 'core', f), 'utf8');
      expect(src, f).not.toMatch(/from ['"]\.\.\/(adapter|website)/);
      expect(src, f).not.toMatch(/from ['"][^'"]*\/website\//);
    }
  });

  test('resolveFile maps clean URLs the way the host does', () => {
    expect(resolveFile(SITE_ROOT, '/cloudspec/', '/cloudspec/')).toBe(join(SITE_ROOT, 'index.html'));
    expect(resolveFile(SITE_ROOT, '/cloudspec/', '/cloudspec/docs/cli')).toBe(join(SITE_ROOT, 'docs/cli.html'));
    expect(resolveFile(SITE_ROOT, '/cloudspec/', '/other/')).toBeNull();
    expect(resolveFile(SITE_ROOT, '/cloudspec/', '/cloudspec/../../etc/passwd')).toBeNull();
  });

  test('the served site lets the browser keep every file but a page and a font for the run', async () => {
    const cache = async (p: string) => (await fetch(base() + p)).headers.get('cache-control');
    expect(await cache(adapter.site.home)).toBeNull();
    expect(await cache(adapter.site.basePath + 'docs/cli')).toBeNull();
    expect(await cache(adapter.site.basePath + 'no-such-page')).toBeNull();
    expect(await cache(adapter.site.basePath + adapter.site.sitemap)).toBe('public, max-age=31536000, immutable');
    // A kept font would be put into every later page that declares it, and counted there (core/work.ts).
    expect(await cache(adapter.site.basePath + 'b10x-fonts/fira-code-semibold-latin.woff2')).toBe('no-store');
  });

  test('cue words match inflections, not longer words', () => {
    expect(wordMatches('syscalls', 'syscall')).toBe(true);
    expect(wordMatches('clipboard', 'cli')).toBe(false);
    expect(score('Copy code to clipboard', [{ word: 'cli', weight: 2 }])).toBe(0);
    expect(score('cloudspec CLI', [{ word: 'cli', weight: 2 }, { word: 'cloudspec check', weight: 3 }])).toBe(2);
    expect(score('cloudspec check', [{ word: 'cloudspec check', weight: 3 }])).toBe(3);
  });

  test('glob and waivers: only open findings waive', () => {
    expect(glob('gate2|*|*|*|search:missing', 'gate2|/cloudspec/docs|1440x900|dark|search:missing')).toBe(true);
    expect(glob('gate2|*|*|*|search:missing', 'gate2|/cloudspec/docs|1440x900|dark|sidebar:missing')).toBe(false);
    const open = parseFinding('UXF-900.md', '---\nid: UXF-900\nstatus: open\nwaives: gate5|*|*|*|axe:x, gate1|/a|*|*|page-scroll\n---\n');
    const closed = parseFinding('UXF-901.md', '---\nid: UXF-901\nstatus: closed\nwaives: gate5|*|*|*|axe:y\n---\n');
    expect(waiverFor([open, closed], 'gate1|/a|1280x800|light|page-scroll')).toBe('UXF-900');
    expect(waiverFor([open, closed], 'gate5|/a|1280x800|light|axe:y')).toBeNull();
  });
});

test.describe('ratchet', () => {
  const tol = { counts: 0, steps: '5%' as const, layout_shift: 0.01 };
  const base: Baseline = {
    about: 't',
    tolerances: tol,
    scenarios: {
      a: { 'axe.serious': { value: 2, tolerance: 0 }, 'screen_only.steps': { value: 20, tolerance: '5%' }, 'layout_shift.cls': { value: 0.05, tolerance: 0.01 } },
    },
  };
  test('equal values pass', () => {
    expect(compare(base, { a: { 'axe.serious': 2, 'screen_only.steps': 20, 'layout_shift.cls': 0.05 } }, null).problems).toEqual([]);
  });
  test('worse beyond tolerance fails; within tolerance passes', () => {
    expect(compare(base, { a: { 'axe.serious': 3, 'screen_only.steps': 21, 'layout_shift.cls': 0.059 } }, null).problems).toEqual([
      'worse: a axe.serious 3 > baseline 2 + 0',
    ]);
    expect(compare(base, { a: { 'axe.serious': 2, 'screen_only.steps': 22, 'layout_shift.cls': 0.05 } }, null).problems[0]).toMatch(/^worse: a screen_only.steps/);
  });
  test('an improvement not taken fails', () => {
    expect(compare(base, { a: { 'axe.serious': 1, 'screen_only.steps': 20, 'layout_shift.cls': 0.05 } }, null).problems[0]).toMatch(/^improvement not taken: a axe.serious/);
  });
  test('a missing value fails, both ways', () => {
    const p = compare(base, { a: { 'axe.serious': 2, 'screen_only.steps': 20 }, b: { x: 0 } }, null).problems;
    expect(p).toContain('missing value: a layout_shift.cls (baseline 0.05)');
    expect(p.some((x) => x.startsWith('missing value: b x'))).toBe(true);
  });
  test('a baseline made worse than main needs a decision id', () => {
    const worse: Baseline = structuredClone(base);
    worse.scenarios.a['axe.serious'].value = 4;
    const m = { a: { 'axe.serious': 4, 'screen_only.steps': 20, 'layout_shift.cls': 0.05 } };
    expect(compare(worse, m, base).problems[0]).toMatch(/^baseline made worse without a decision id/);
    worse.scenarios.a['axe.serious'].decision = 'R-02';
    expect(compare(worse, m, base).problems).toEqual([]);
  });
  test('update refuses a worse value without a decision id', () => {
    const m = { a: { 'axe.serious': 3, 'screen_only.steps': 20, 'layout_shift.cls': 0.05 } };
    expect(update(base, m, tol, 't').refused.length).toBe(1);
    expect(update(base, m, tol, 't', 'R-02').baseline.scenarios.a['axe.serious']).toEqual({ value: 3, tolerance: 0, decision: 'R-02' });
  });
});

test.describe('findings', () => {
  const rec = (status: string, sev: string, asset: string) =>
    `---\nid: UXF-001\ntitle: t\nclass: layout\nseverity: ${sev}\nmetric: m\nstatus: ${status}\nfound_by: f\nfound_on: A\nevidence_recording: none\nevidence_screenshot: none\nevidence_lines: none\nregression_asset: ${asset}\n---\nbody\n`;
  test('a closed S1/S2 record without a regression asset fails', () => {
    expect(findingProblems([parseFinding('UXF-001.md', rec('closed', 'S2', 'none'))], REPO)).toEqual(['UXF-001.md: closed S2 without a regression asset']);
    expect(findingProblems([parseFinding('UXF-001.md', rec('closed', 'S1', 'ux/tests/nope.spec.ts::x'))], REPO)[0]).toMatch(/does not exist/);
    expect(findingProblems([parseFinding('UXF-001.md', rec('closed', 'S1', 'ux/tests/l2-layout.spec.ts::x'))], REPO)).toEqual([]);
    expect(findingProblems([parseFinding('UXF-001.md', rec('closed', 'S3', 'none'))], REPO)).toEqual([]);
    expect(findingProblems([parseFinding('UXF-001.md', rec('open', 'S1', 'none'))], REPO)).toEqual([]);
  });
  test('the findings dir holds well-formed records, none closed S1/S2 without an asset', () => {
    expect(findingProblems(FINDINGS, REPO)).toEqual([]);
  });
});


async function fixture(page: Page, pages: Record<string, string>): Promise<string> {
  await page.route('http://fixture.test/**', (route) => {
    const p = new URL(route.request().url()).pathname;
    const body = pages[p];
    return body ? route.fulfill({ contentType: 'text/html', body }) : route.fulfill({ status: 404, body: 'nf' });
  });
  return 'http://fixture.test';
}

const shell = (main: string, extra = '') =>
  `<html><body style="margin:0"><a href="#m" class="skip">Skip to main content</a><nav aria-label="Main" style="position:fixed;top:0;left:0;right:0;height:40px;background:#eee">` +
  `<a href="/">Home</a> <button aria-label="Switch between dark and light mode">t</button></nav>${extra}<main id="m" tabindex="-1" style="margin-top:50px">${main}</main></body></html>`;

test('the browser reaches the local site and nothing else: another host, a name and another local port get the closed proxy', async ({ page }) => {
  const site = new URL(base());
  expect((await page.goto(base() + adapter.site.home))?.status()).toBe(200);
  // TEST-NET-1 and a reserved name reach no one either way; the answer says the request went to the
  // closed proxy and not to the address (that would be a refused connection, a time-out or a failed
  // name lookup).
  const otherPort = Number(site.port) === 65535 ? 1 : Number(site.port) + 1;
  for (const url of ['http://192.0.2.1/', 'http://example.invalid/', `http://127.0.0.1:${otherPort}/`, `http://localhost:${site.port}/`]) {
    const resp = await page.goto(url, { timeout: 10_000 });
    expect([resp?.status(), resp?.headers()['x-closed-proxy']], url).toEqual([403, '1']);
  }
  await expect(page.goto('https://192.0.2.1/', { timeout: 10_000 })).rejects.toThrow(/net::ERR_TUNNEL_CONNECTION_FAILED/);
});

test.describe('break-tests: each layout check can fail', () => {
  test.use({ viewport: { width: 800, height: 600 } });

  test('overflow past the viewport and past the parent fail; a scrolling code block is allowed', async ({ page }) => {
    const base = await fixture(page, {
      '/': shell(
        '<div style="width:300px;white-space:nowrap">' + 'word '.repeat(12) + '</div>' +
          '<pre style="overflow-x:auto;width:200px"><code>' + 'x'.repeat(400) + '</code></pre>' +
          '<p><svg width="1200" height="10"></svg></p>',
      ),
    });
    await page.goto(base + '/');
    const r = await measureOverflow(page, adapter.scrollContainersAllowed);
    expect(r.docScroll).toBeGreaterThan(0);
    expect(r.overflow.map((o) => o.against).sort()).toEqual(['parent', 'viewport']);
    expect(r.scrollContainers.map((c) => [c.axis, c.allowed])).toEqual([['x', true]]);
  });

  test('axe runs only the rules of the tags it is given, or only the rules it is given', async ({ page }) => {
    // No alt text (image-alt, wcag2a) and text outside every landmark (region, best-practice only).
    const base = await fixture(page, { '/': '<html lang="en"><head><title>t</title></head><body><p>outside</p><main><img src="data:,"></main></body></html>' });
    await page.goto(base + '/');
    const ids = async (only: Parameters<typeof runAxe>[1]) => (await runAxe(page, only)).map((v) => v.id).sort();
    expect(await ids({ tags: ['wcag2a'] })).toEqual(['image-alt']);
    expect(await ids({ rules: ['region'] })).toEqual(['region']);
  });

  test('axe checks inside a frame of the page, and leaves the frames out when told to', async ({ page }) => {
    // The image without alt text is only inside the frame; the page itself passes.
    const base = await fixture(page, {
      '/': '<html lang="en"><head><title>t</title></head><body><main><p>page</p><iframe title="drawing" src="/inner"></iframe></main></body></html>',
      '/inner': '<html lang="en"><head><title>inner</title></head><body><main><img src="data:,"></main></body></html>',
    });
    await page.goto(base + '/');
    await loadFrames(page);
    const inFrame = await runAxe(page, { tags: ['wcag2a'] });
    expect(inFrame.map((v) => [v.id, v.nodes.map((n) => n.target)])).toEqual([['image-alt', [['iframe', 'img']]]]);
    expect(await runAxe(page, { tags: ['wcag2a'] }, { excludeFrames: true })).toEqual([]);
  });

  test('a box that scrolls on its own, on either axis, is a scroll container that is not allowed', async ({ page }) => {
    const base = await fixture(page, {
      '/': shell(
        '<div class="pane" style="max-height:100px;overflow:auto">' + '<p>line</p>'.repeat(30) + '</div>' +
          '<div class="table-wrap" style="width:200px;overflow-x:auto"><table><tr><td style="white-space:nowrap">' + 'cell '.repeat(60) + '</td></tr></table></div>',
      ),
    });
    await page.goto(base + '/');
    const r = await measureOverflow(page, adapter.scrollContainersAllowed);
    expect(r.scrollContainers.map((c) => [c.axis, c.in, c.allowed])).toEqual([
      ['y', 'page', false],
      ['x', 'page', false],
    ]);
  });

  test('a frame with its own scroll bar, a frame that cuts its document off, and a pane inside a frame fail; a frame sized to its document passes', async ({ page }) => {
    const tall = '<html><body style="margin:0">' + '<p>row</p>'.repeat(60) + '</body></html>';
    const cut = '<html style="overflow:hidden"><body style="margin:0">' + '<p>row</p>'.repeat(60) + '</body></html>';
    const pane = '<!doctype html><html><body style="margin:0"><div style="height:200px;overflow-y:auto">' + '<p>row</p>'.repeat(30) + '</div></body></html>';
    const fits = '<!doctype html><html><body style="margin:0"><div style="height:200px">one row</div></body></html>';
    const base = await fixture(page, {
      '/': shell(
        '<iframe src="/tall" style="width:300px;height:200px;border:0"></iframe>' +
          '<iframe src="/cut" style="width:300px;height:200px;border:0"></iframe>' +
          '<iframe src="/pane" style="width:300px;height:200px;border:0"></iframe>' +
          '<iframe src="/fits" style="width:300px;height:200px;border:1px solid"></iframe>',
      ),
      '/tall': tall,
      '/cut': cut,
      '/pane': pane,
      '/fits': fits,
    });
    await page.goto(base + '/');
    await loadFrames(page, 50, 3000);
    const r = await measureOverflow(page, adapter.scrollContainersAllowed);
    expect(r.frames.map((f) => [f.src, frameOverflows(f), f.border])).toEqual([
      ['/tall', true, 0],
      ['/cut', true, 0],
      ['/pane', false, 0],
      ['/fits', false, 2],
    ]);
    expect(r.scrollContainers.map((c) => [c.axis, c.in, c.allowed])).toEqual([['y', '/pane', false]]);
  });

  test("a frame's document is measured against the box inside its border: one pixel past it fails", async ({ page }) => {
    const doc = (h: number) => `<html><body style="margin:0"><div style="height:${h}px"></div></body></html>`;
    const base = await fixture(page, {
      '/': shell(
        '<iframe src="/over" style="width:300px;height:200px;border:1px solid;box-sizing:border-box"></iframe>' +
          '<iframe src="/exact" style="width:300px;height:200px;border:1px solid;box-sizing:border-box"></iframe>',
      ),
      '/over': doc(199),
      '/exact': doc(198),
    });
    await page.goto(base + '/');
    await loadFrames(page, 50, 3000);
    const r = await measureOverflow(page, adapter.scrollContainersAllowed);
    expect(r.frames.map((f) => [f.src, frameOverflows(f)])).toEqual([
      ['/over', true],
      ['/exact', false],
    ]);
  });

  test('a frame taller than the content of its document fails: empty space under a drawing', async ({ page }) => {
    const doc = '<!doctype html><html><body style="margin:0"><div style="height:120px"></div></body></html>';
    const base = await fixture(page, {
      '/': shell('<iframe src="/short" style="width:300px;height:200px;border:0"></iframe><iframe src="/fits" style="width:300px;height:120px;border:0"></iframe>'),
      '/short': doc,
      '/fits': doc,
    });
    await page.goto(base + '/');
    await loadFrames(page, 50, 3000);
    const r = await measureOverflow(page, adapter.scrollContainersAllowed);
    expect(r.frames.map((f) => [f.src, frameOverflows(f)])).toEqual([
      ['/short', true],
      ['/fits', false],
    ]);
  });

  test('a hidden box that would scroll (a closed menu drawer) is no scroll container', async ({ page }) => {
    const box = (style: string) => `<div style="height:50px;overflow-y:auto;${style}">` + '<p>row</p>'.repeat(10) + '</div>';
    const base = await fixture(page, { '/': shell(box('visibility:hidden') + box('')) });
    await page.goto(base + '/');
    const r = await measureOverflow(page, adapter.scrollContainersAllowed);
    expect(r.scrollContainers.length).toBe(1);
  });

  test('a clean page passes the overflow check', async ({ page }) => {
    const base = await fixture(page, { '/': shell('<p>hello</p>') });
    await page.goto(base + '/');
    const r = await measureOverflow(page, adapter.scrollContainersAllowed);
    expect(r).toEqual({ docScroll: 0, overflow: [], scrollContainers: [], frames: [], clipped: [] });
  });

  test('always-visible: missing, covered and clipped are reported', async ({ page }) => {
    const base = await fixture(page, {
      '/': shell('<p>x</p>', '<div style="position:fixed;top:0;right:0;width:200px;height:40px;background:red"></div>'),
    });
    await page.goto(base + '/');
    // The site's toggle applies from 997 px; at 800 px it is n/a, and the checks below run without that bound.
    expect((await checkAlwaysVisible(page, adapter.alwaysVisible, '/cloudspec/docs/x')).find((v) => v.name === 'theme toggle')?.status).toBe('n/a');
    const always = adapter.alwaysVisible.map((a) => (a.name === 'theme toggle' ? { ...a, minWidth: undefined } : a));
    const r = await checkAlwaysVisible(page, always, '/cloudspec/docs/x');
    expect(Object.fromEntries(r.map((v) => [v.name, v.status]))).toEqual({
      navbar: 'ok',
      'theme toggle': 'ok',
      sidebar: 'n/a',
    });
    await page.setViewportSize({ width: 1100, height: 600 });
    expect((await checkAlwaysVisible(page, always, '/cloudspec/docs/x')).find((v) => v.name === 'sidebar')?.status).toBe('missing');
    await page.setViewportSize({ width: 800, height: 600 });
    await page.addStyleTag({ content: 'button{position:fixed;top:10px;right:20px}' });
    const covered = await checkAlwaysVisible(page, always, '/cloudspec/');
    expect(covered.find((v) => v.name === 'theme toggle')?.status).toBe('covered');
    await page.addStyleTag({ content: 'button{position:fixed;top:-20px;right:auto;left:0}' });
    const clipped = await checkAlwaysVisible(page, always, '/cloudspec/');
    expect(clipped.find((v) => v.name === 'theme toggle')?.status).toBe('clipped');
  });

  test('reach page-scroll: a column below the screen passes; one that scrolls on its own, lies in such a box or is pinned and cut fails', async ({ page }) => {
    const links = '<a href="/a">a</a>'.repeat(40).replace(/<\/a>/g, '</a><br>');
    const column = (style: string, inner = '') => `<div style="${style}"><nav aria-label="Docs sidebar" style="${inner}">${links}</nav></div>`;
    const base = await fixture(page, {
      '/flow': shell(column('')),
      '/own': shell(column('', 'height:200px;overflow-y:auto')),
      '/inside': shell(column('height:200px;overflow:auto')),
      '/pinned-cut': shell(column('position:fixed;top:0;left:0;width:200px;overflow:visible')),
      '/pinned-fits': shell(column('position:sticky;top:40px')).replace(links, '<a href="/a">a</a>'),
    });
    await page.setViewportSize({ width: 1100, height: 400 });
    const sidebar = adapter.alwaysVisible.find((a) => a.name === 'sidebar')!;
    expect(sidebar.reach).toBe('page-scroll');
    const status = async (p: string) => {
      await page.goto(base + p);
      return (await checkAlwaysVisible(page, [sidebar], '/cloudspec/docs/x'))[0].status;
    };
    expect(await status('/flow')).toBe('ok');
    expect(await status('/own')).toBe('nested-scroll');
    expect(await status('/inside')).toBe('nested-scroll');
    expect(await status('/pinned-cut')).toBe('pinned-cut');
    expect(await status('/pinned-fits')).toBe('ok');
    // The same column held to the screen instead: below the fold it is clipped.
    await page.goto(base + '/flow');
    expect((await checkAlwaysVisible(page, [{ ...sidebar, reach: 'in-view' }], '/cloudspec/docs/x'))[0].status).toBe('clipped');
  });

  test('keyboard: a missing skip link and an unreachable target fail', async ({ page }) => {
    const base = await fixture(page, {
      '/': shell('<p>x</p>'),
      '/noskip': shell('<p>x</p>').replace('<a href="#m" class="skip">Skip to main content</a>', ''),
      '/nobutton': shell('<p>x</p>').replace(/<button[^>]*>t<\/button>/, ''),
    });
    const targets = adapter.alwaysVisible.filter((a) => adapter.keyboard.mustReach.includes(a.name)).map((a) => ({ name: a.name, locate: a.locate }));
    const ok = await keyboardWalk(page, base + '/', adapter.keyboard.skipLink, targets, 10);
    expect(ok).toEqual({ skipLinkFirst: true, skipMovesFocus: true, reached: { navbar: true, 'theme toggle': true } });
    // A page already open there with nothing focused is walked as it stands, without loading it again;
    // one with focus moved is loaded again.
    await page.goto(base + '/');
    let loads = 0;
    const count = () => void loads++;
    page.on('load', count);
    expect(await keyboardWalk(page, base + '/', adapter.keyboard.skipLink, targets, 10)).toEqual(ok);
    page.off('load', count);
    expect(loads, 'page loads of a walk on the page as loaded').toBe(0);
    await page.goto(base + '/');
    await page.locator('button').focus();
    expect(await keyboardWalk(page, base + '/', adapter.keyboard.skipLink, targets, 10)).toEqual(ok);
    const bad = await keyboardWalk(page, base + '/noskip', adapter.keyboard.skipLink, targets, 10);
    expect(bad.skipLinkFirst).toBe(false);
    const none = await keyboardWalk(page, base + '/nobutton', adapter.keyboard.skipLink, targets, 10);
    expect(none.reached['theme toggle']).toBe(false);
  });

  test('screen-only user: follows a visible link, ignores a covered one, and fails when nothing matches', async ({ page }) => {
    const base = await fixture(page, {
      '/': shell('<a href="/decoy">Secret guide</a>', '<div style="position:fixed;top:50px;left:0;width:300px;height:40px;background:#000"></div>').replace('<a href="/">Home</a>', '<a href="/docs">Documentation</a>'),
      '/docs': shell('<a href="/secret">Secret fields</a>'),
      '/secret': shell('<h1 id="secret">Secret</h1>'),
    });
    const card = { kind: 'task' as const, goal: 'g', persona: 'p', card: 'anchor' as const, start: '/', cues: [{ word: 'secret', weight: 3 }] };
    const opts = { base, primary: 'main', hubWords: ['documentation'], maxActions: 6, maxScrolls: 2, settleMs: 0 };
    const r = await runScreenOnly(page, card, { path: '/secret', hashes: [] }, opts);
    expect(r.reached).toBe(true);
    expect(r.trace.filter((s) => s.action.startsWith('click')).map((s) => s.action)).toEqual(['click link "Documentation" (hub)', 'click link "Secret fields"']);
    const miss = await runScreenOnly(page, { ...card, cues: [{ word: 'kotlin', weight: 3 }] }, { path: '/secret', hashes: [] }, { ...opts, hubWords: [] });
    expect(miss.reached).toBe(false);
  });

  test('screen-only user: a truth with a text is reached only once that text is in view, and scrolling finds it', async ({ page }) => {
    const base = await fixture(page, { '/rules': shell('<p>top</p>' + '<p>filler</p>'.repeat(80) + '<table><tr><td><code>part_block_removed</code></td></tr></table>') });
    await page.goto(base + '/rules');
    const truth = { path: '/rules', hashes: [], text: 'part_block_removed' };
    expect(await atTruth(page, base, truth)).toBe(false);
    const card = { kind: 'task' as const, goal: 'g', persona: 'p', card: 'anchor' as const, start: '/rules', cues: [{ word: 'nothing here', weight: 3 }] };
    const r = await runScreenOnly(page, card, truth, { base, primary: 'main', hubWords: [], maxActions: 12, maxScrolls: 10, settleMs: 0 });
    expect(r.reached).toBe(true);
    expect(r.trace.every((s) => s.action === 'PageDown')).toBe(true);
  });

  test('screen-only user: never takes more actions than the cap, and says it stood on the page when only the section was missed', async ({ page }) => {
    const base = await fixture(page, { '/long': shell('<p>top</p>' + '<p>filler</p>'.repeat(200) + '<h2 id="far">Far</h2>') });
    const card = { kind: 'task' as const, goal: 'g', persona: 'p', card: 'anchor' as const, start: '/long', cues: [{ word: 'nothing here', weight: 3 }] };
    const r = await runScreenOnly(page, card, { path: '/long', hashes: ['#far'] }, { base, primary: 'main', hubWords: [], maxActions: 3, maxScrolls: 10, settleMs: 0 });
    expect(r.reached).toBe(false);
    expect(r.actions).toBeLessThanOrEqual(3);
    expect(r.reason).toBe('on /long, #far not in view after 3 actions');
  });

  test("screen-only user: a heading's own anchor link is no step; a link to another section of the page is", async ({ page }) => {
    const base = await fixture(page, {
      '/page': shell('<h2 id="secret-rules">Secret rules <a href="#secret-rules" aria-label="Direct link to Secret rules">#</a></h2><a href="#secret-fields">Secret fields</a>' + '<p>filler</p>'.repeat(200) + '<h2 id="secret-fields">Fields</h2>'),
    });
    const card = { kind: 'task' as const, goal: 'g', persona: 'p', card: 'anchor' as const, start: '/page', cues: [{ word: 'secret', weight: 3 }] };
    const r = await runScreenOnly(page, card, { path: '/page', hashes: ['#secret-fields'] }, { base, primary: 'main', hubWords: [], maxActions: 4, maxScrolls: 2, settleMs: 0 });
    expect(r.trace.map((s) => s.action)).toEqual(['click link "Secret fields"']);
    expect(r.reached).toBe(true);
  });
});

test.describe('round runs the regression assets', () => {
  test('a round runs the L1 specs beside the layout (with the findings tests), screen-only and contact-sheet specs', () => {
    for (const f of ['l1-core.spec.ts', 'l2-layout.spec.ts', 'l3-screen-only.spec.ts', 'round-shots.spec.ts'])
      expect(specPattern('round').test(f), f).toBe(true);
    expect(specPattern('check').test('round-shots.spec.ts')).toBe(false);
    expect(specPattern('round').test('l2-findings.ts'), 'the findings checks are a module that l2-layout registers').toBe(false);
  });

  test('assetResults reads every l1 test and every finding test (title UXF-nnn) from a Playwright report, nested suites included', () => {
    const t = (title: string, status: string) => ({ title, tests: [{ status }] });
    const report = {
      suites: [
        {
          file: 'l2-layout.spec.ts',
          specs: [t('L2 page-home light', 'expected'), t('UXF-024 a', 'expected')],
          suites: [{ title: '/cloudspec/docs/x', file: 'l2-layout.spec.ts', specs: [t('L2 page-x light', 'expected'), t('UXF-001 a', 'expected'), t('UXF-002 b', 'unexpected')] }],
        },
        { file: 'l1-core.spec.ts', specs: [], suites: [{ title: 'core', file: 'l1-core.spec.ts', specs: [t('c', 'expected')] }] },
      ],
    };
    expect(assetResults(report)).toEqual([
      { file: 'l2-layout.spec.ts', title: 'UXF-024 a', ok: true, finding: true },
      { file: 'l2-layout.spec.ts', title: '/cloudspec/docs/x › UXF-001 a', ok: true, finding: true },
      { file: 'l2-layout.spec.ts', title: '/cloudspec/docs/x › UXF-002 b', ok: false, finding: true },
      { file: 'l1-core.spec.ts', title: 'core › c', ok: true, finding: false },
    ]);
  });
});

test.describe('round names the pages of its scroll containers', () => {
  const unit = (path: string, viewport: string, sizes: [number, number, boolean][]) => ({
    path,
    viewport,
    overflow: { scrollContainers: sizes.map(([scroll, client, allowed]) => ({ desc: 'div.table-wrap', axis: 'y' as const, scroll, client, in: 'page', allowed })) },
  });
  const units = [
    unit('/cloudspec/docs/a', '1440x900', [[900, 320, false]]),
    unit('/cloudspec/docs/a', '1280x800', [[1000, 320, false], [4000, 700, true]]),
    unit('/cloudspec/docs/b', '1280x800', [[754, 703, true]]),
    unit('/cloudspec/docs/c', '1440x900', []),
  ];

  test('scrollContainerPages counts per page, keeps the widest that is not allowed before any allowed one, and reads the last round', () => {
    expect(scrollContainerPages(units, [{ path: '/cloudspec/docs/a', count: 2 }, { path: '/cloudspec/docs/gone', count: 4 }])).toEqual([
      { path: '/cloudspec/docs/a', count: 3, widest: '1000 in 320 (y, not allowed) at 1280x800', last: 2 },
      { path: '/cloudspec/docs/b', count: 1, widest: '754 in 703 (y) at 1280x800', last: 0 },
      { path: '/cloudspec/docs/gone', count: 0, widest: '', last: 4 },
    ]);
    expect(scrollContainerPages(units, null).map((p) => p.last)).toEqual([null, null]);
  });

  test('scrollContainerLines prints one row per page with this round and the last', () => {
    const lines = scrollContainerLines(scrollContainerPages(units, null));
    expect(lines[0]).toBe('| page | this round | last round | widest (content in box, px) |');
    expect(lines[2]).toBe('| `/cloudspec/docs/a` | 3 | – | 1000 in 320 (y, not allowed) at 1280x800 |');
  });
});

test.describe('gate counts', () => {
  test('gate 5 counts only the units on which axe and the keyboard walk ran', () => {
    const page = (viewport: string, axeRan: boolean) => ({ kind: 'page', scenario: 's', path: '/p', viewport, theme: 'light', gating: true, axeRan, failures: [] }) as unknown as Result;
    const g = gateCounts([page('1440x900', true), page('1280x800', false)]);
    expect(g.gate1.checked).toBe(2);
    expect(g.gate5.checked).toBe(1);
  });

  test('the ratchet holds the allowed scroll boxes (code) apart from those gate 1 fails', () => {
    const page = (viewport: string, allowed: boolean[]) =>
      ({
        kind: 'page',
        scenario: 's',
        path: '/p',
        viewport,
        theme: 'light',
        gating: true,
        axeRan: false,
        failures: [],
        overflow: { docScroll: 0, overflow: [], frames: [], scrollContainers: allowed.map((a) => ({ allowed: a })) },
        visible: { top: [], bottom: [] },
        shift: { afterReady: 0 },
        axe: { counts: {} },
      }) as unknown as Result;
    const m = toMeasured([page('1440x900', [true, true, false]), page('1280x800', [true])]);
    expect(m.s['layout.scroll_containers']).toBe(1);
    expect(m.s['layout.scroll_containers_allowed']).toBe(3);
  });
});

test.describe('the test step says where its time goes', () => {
  test('testDurations lists the slowest tests and fileDurations the time per spec file, from a Playwright report', () => {
    const t = (title: string, ...durations: number[]) => ({ title, tests: [{ results: durations.map((duration) => ({ duration })) }] });
    const report = {
      suites: [
        { title: 'l2-layout.spec.ts', file: 'l2-layout.spec.ts', specs: [t('L2 a light', 3000), t('L2 a dark', 1000)] },
        { title: 'l1-core.spec.ts', file: 'l1-core.spec.ts', specs: [], suites: [{ title: 'core', file: 'l1-core.spec.ts', specs: [t('c', 200, 300)] }] },
      ],
    };
    expect(testDurations(report).map((d) => [d.title, d.ms])).toEqual([
      ['L2 a light', 3000],
      ['L2 a dark', 1000],
      ['core › c', 500],
    ]);
    expect(fileDurations(report)).toEqual([
      { file: 'l2-layout.spec.ts', tests: 2, ms: 4000 },
      { file: 'l1-core.spec.ts', tests: 1, ms: 500 },
    ]);
  });
});

test.describe('round names its tree', () => {
  test('the changed files of the tree leave out the rounds dir the round writes itself', () => {
    const porcelain = [' M ux/rounds/trend.md', '?? ux/rounds/R-02/', ' M website/src/site.css', '?? ux/tests/new.spec.ts', ''].join('\n');
    expect(changedFiles(porcelain, 'ux/rounds/')).toBe(2);
    // git() trims its output, so the first line may have lost its leading space.
    expect(changedFiles(porcelain.trim(), 'ux/rounds/')).toBe(2);
  });
});

test.describe('the test step runs as the runner does', () => {
  // A fake /sys/devices/system/cpu: one sibling list per CPU.
  const sysfs = (name: string, siblings: string[]): string => {
    const dir = join(OUT, 'cpu-sysfs', name);
    rmSync(dir, { recursive: true, force: true });
    siblings.forEach((s, i) => {
      mkdirSync(join(dir, `cpu${i}`, 'topology'), { recursive: true });
      writeFileSync(join(dir, `cpu${i}`, 'topology', 'thread_siblings_list'), s + '\n');
    });
    return dir;
  };
  const cpus = (dir: string, n?: number) =>
    execFileSync('sh', [join(UX, 'test-step.sh'), '--cpus', ...(n ? [String(n)] : [])], { env: { ...process.env, UX_CPU_SYSFS: dir }, encoding: 'utf8' }).trim();

  test('4 logical CPUs, whole cores with their SMT siblings, lowest core first; all of them on a machine of 4', () => {
    expect(cpus(sysfs('smt-8', ['0,4', '1,5', '2,6', '3,7', '0,4', '1,5', '2,6', '3,7']))).toBe('0,4,1,5');
    expect(cpus(sysfs('range-4', ['0-1', '0-1', '2-3', '2-3']))).toBe('0,1,2,3');
    expect(cpus(sysfs('no-smt-8', ['0', '1', '2', '3', '4', '5', '6', '7']))).toBe('0,1,2,3');
    expect(cpus(sysfs('smt-8', ['0,4', '1,5', '2,6', '3,7', '0,4', '1,5', '2,6', '3,7']), 6)).toBe('0,4,1,5,2,6');
    expect(cpus(join(OUT, 'cpu-sysfs', 'none'))).toBe('0,1,2,3');
  });
});

test.describe('the test step is bounded by its work here and by 120 s of wall time in CI', () => {
  // test-step.sh --run runs a command as the step runs Playwright (bounds and work count), without
  // taking CPUs; its work count goes to <UX_OUT>/work/work.json. A key set to undefined is unset.
  const step = (name: string, env: Record<string, string | undefined>, ...command: string[]) => {
    const out = join(OUT, 'step-runs', name);
    rmSync(out, { recursive: true, force: true });
    const e: Record<string, string | undefined> = { ...process.env, UX_OUT: out, ...env };
    for (const [k, v] of Object.entries(env)) if (v === undefined) delete e[k];
    const r = spawnSync('sh', [join(UX, 'test-step.sh'), '--run', ...command], { env: e as NodeJS.ProcessEnv, encoding: 'utf8', timeout: 30_000 });
    const file = join(out, 'work', 'work.json');
    return { status: r.status, text: `${r.stdout}${r.stderr}`, work: existsSync(file) ? JSON.parse(readFileSync(file, 'utf8')) : null };
  };

  test('over its wall budget the step fails in CI only; here it prints its wall time and passes', () => {
    const ci = step('ci', { CI: 'true', UX_STEP_BUDGET_S: '0.2' }, 'sleep', '0.5');
    expect(ci.status, ci.text).toBe(1);
    expect(ci.text).toMatch(/over its budget of 0\.2 s in CI/);
    const local = step('local', { CI: undefined, UX_STEP_BUDGET_S: '0.2' }, 'sleep', '0.5');
    expect(local.status, local.text).toBe(0);
    expect(local.text).toMatch(/wall time \d+\.\d s/);
    expect(local.text).not.toMatch(/over its budget/);
    // Playwright's own bound of the run: 120 s in CI, the hang guard here.
    expect(globalTimeoutMs({ CI: 'true' })).toBe(120_000);
    expect(globalTimeoutMs({})).toBe(480_000);
    expect(globalTimeoutMs({ UX_HANG_S: '30' })).toBe(30_000);
  });

  test('a step that hangs is ended by the hang guard', () => {
    const r = step('hang', { CI: undefined, UX_HANG_S: '1' }, 'sleep', '20');
    expect(r.status, r.text).not.toBe(0);
    expect(r.text).toMatch(/ended by the hang guard after 1 s/);
  });

  test('a host without a counter of retired instructions says so and the step goes on without the count', () => {
    const none = step('no-perf', { CI: undefined, UX_PERF: join(OUT, 'step-runs', 'no-such-perf') }, 'true');
    expect(none.status, none.text).toBe(0);
    expect(none.text).toMatch(/instructions not counted: no perf on this host/);
    expect(none.work).toEqual(expect.objectContaining({ instructions: null, reason: 'no perf on this host' }));
    const refused = step('perf-refuses', { CI: undefined, UX_PERF: 'false' }, 'true');
    expect(refused.status, refused.text).toBe(0);
    expect(refused.text).toMatch(/instructions not counted: perf refused to count/);
    expect(refused.work?.instructions).toBeNull();
  });
});

test.describe('the work count in the ratchet', () => {
  const tolerances = { counts: 0, steps: '5%' as const, layout_shift: 0.01, instructions: '4%' as const };
  const page = (theme: string, viewport: string, network?: { requests: number; bytes: number }) =>
    ({
      kind: 'page',
      scenario: 'page-a',
      path: '/p',
      viewport,
      theme,
      gating: true,
      axeRan: false,
      failures: [],
      overflow: { docScroll: 0, overflow: [], frames: [], scrollContainers: [] },
      visible: { top: [], bottom: [] },
      shift: { afterReady: 0 },
      axe: { counts: {} },
      ...(network ? { network } : {}),
    }) as unknown as Result;
  const loads = { requests: 20, bytes: 500_000 };
  const results = [page('light', '1440x900', loads), page('light', '1280x800'), page('dark', '1440x900', loads), page('dark', '1280x800')];

  test('the bytes and requests of a page are summed over its themes and held exactly: one more byte or request fails', () => {
    const m = toMeasured(results);
    expect(m['page-a']['network.requests']).toBe(40);
    expect(m['page-a']['network.bytes']).toBe(1_000_000);
    expect(toleranceFor('network.bytes', tolerances)).toBe(0);
    expect(toleranceFor('network.requests', tolerances)).toBe(0);
    const { baseline } = update(null, m, tolerances, 't');
    expect(compare(baseline, m, null).problems).toEqual([]);
    const heavier = structuredClone(m);
    heavier['page-a']['network.bytes'] += 1;
    expect(compare(baseline, heavier, null).problems).toEqual(['worse: page-a network.bytes 1000001 > baseline 1000000 + 0']);
    const more = structuredClone(m);
    more['page-a']['network.requests'] += 1;
    expect(compare(baseline, more, null).problems).toEqual(['worse: page-a network.requests 41 > baseline 40 + 0']);
    expect(update(baseline, more, tolerances, 't').refused).toEqual(['page-a network.requests: 40 -> 41 is worse; pass --decision <id>']);
  });

  test('the instructions are held within their tolerance both ways: worse beyond it fails, and better beyond it must be taken', () => {
    const { scenario, key } = INSTRUCTIONS;
    expect(toleranceFor(key, tolerances)).toBe('4%');
    const at = (n: number) => ({ [scenario]: { [key]: n } });
    const { baseline } = update(null, at(1000e9), tolerances, 't');
    for (const n of [970e9, 1000e9, 1030e9]) expect(compare(baseline, at(n), null).problems, String(n)).toEqual([]);
    expect(compare(baseline, at(1050e9), null).problems[0]).toMatch(/^worse: step work\.instructions/);
    expect(compare(baseline, at(950e9), null).problems[0]).toMatch(/^improvement not taken: step work\.instructions/);
    // Within the tolerance --update keeps the recorded count, so a second run does not move the file.
    expect(update(baseline, at(1030e9), tolerances, 't').baseline.scenarios[scenario][key].value).toBe(1000e9);
    expect(update(baseline, at(1050e9), tolerances, 't').refused).toHaveLength(1);
  });

  test('a run without the counter skips the instructions: no missing value, and --update keeps the recorded count', () => {
    const { baseline } = update(null, { ...toMeasured(results), step: { 'work.instructions': 1000e9 } }, tolerances, 't');
    const w = workMeasured({ instructions: null, reason: 'no perf on this host' });
    expect(w.uncounted).toEqual(['step work.instructions']);
    expect(w.measured).toEqual({});
    const now = { ...toMeasured(results), ...w.measured };
    expect(compare(baseline, now, null).problems).toEqual(['missing value: step work.instructions (baseline 1000000000000)']);
    expect(compare(baseline, now, null, w.uncounted).problems).toEqual([]);
    expect(update(baseline, now, tolerances, 't', undefined, w.uncounted).baseline.scenarios.step['work.instructions'].value).toBe(1000e9);
    expect(workMeasured({ instructions: 5e9 }).measured).toEqual({ step: { 'work.instructions': 5e9 } });
    expect(workMeasured(null).uncounted).toEqual(['step work.instructions']);
    expect(parsePerf('# started on x\n\n1234567,,instructions:u,251248,100.00,,\n')).toBe(1234567);
    expect(parsePerf('<not supported>,,instructions:u,0,100.00,,\n')).toBeNull();
  });

  test('pageNetwork counts what a page and its frames load, by request and body bytes, the same from the cache as from the server', async ({ page }) => {
    const files: Record<string, [string, string]> = {
      '/': ['text/html', '<html><body><img src="/a.svg" alt=""><iframe src="/f"></iframe></body></html>'],
      '/a.svg': ['image/svg+xml', '<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"></svg>'],
      '/f': ['text/html', '<html><body><img src="/b.svg" alt=""></body></html>'],
      '/b.svg': ['image/svg+xml', '<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20"></svg>'],
    };
    await page.route('http://fixture.test/**', (route) => {
      const f = files[new URL(route.request().url()).pathname];
      return f ? route.fulfill({ contentType: f[0], body: f[1] }) : route.fulfill({ status: 404, body: '' });
    });
    await page.goto('http://fixture.test/', { waitUntil: 'load' });
    const bytes = Object.values(files).reduce((a, [, body]) => a + body.length, 0);
    expect(await pageNetwork(page)).toEqual({ requests: 4, bytes });

    // A page of the site loaded again takes its scripts and styles from the browser's cache.
    const url = base() + adapter.site.basePath + 'docs/cli';
    await page.goto(url, { waitUntil: 'load' });
    await whenReady(page, adapter.ready);
    const first = await pageNetwork(page);
    await page.goto(url, { waitUntil: 'load' });
    await whenReady(page, adapter.ready);
    expect(first.requests).toBeGreaterThan(3);
    expect(first.bytes).toBeGreaterThan(10_000);
    expect(await pageNetwork(page)).toEqual(first);
  });

  test('pageNetwork leaves out a prefetch, not the script of the page at the same address, and a page counts the same whatever was loaded before it', async ({ page, browser }) => {
    const files: Record<string, [string, string]> = {
      '/': ['text/html', '<html><head><script src="/s.js"></script></head><body><p>x</p></body></html>'],
      '/s.js': ['text/javascript', `for (const h of ['/s.js', '/p.js']) { const l = document.createElement('link'); l.rel = 'prefetch'; l.href = h; document.head.append(l); }`],
      '/p.js': ['text/javascript', '// a page not loaded yet'],
    };
    await page.route('http://fixture.test/**', (route) => {
      const f = files[new URL(route.request().url()).pathname];
      return f ? route.fulfill({ contentType: f[0], body: f[1] }) : route.fulfill({ status: 404, body: '' });
    });
    await page.goto('http://fixture.test/', { waitUntil: 'load' });
    await expect.poll(() => page.evaluate(() => performance.getEntriesByType('resource').length)).toBeGreaterThanOrEqual(2);
    expect(await pageNetwork(page)).toEqual({ requests: 2, bytes: files['/'][1].length + files['/s.js'][1].length });

    // The first page loads a semibold code font that the second declares and does not use: the
    // second counts the same after it as alone.
    const before = adapter.site.basePath + 'docs/blocks/5-workloads';
    const after = adapter.site.basePath + 'docs/blocks/5-workloads-2';
    const count = async (paths: string[]) => {
      const context = await browser.newContext();
      const p = await context.newPage();
      for (const path of paths) {
        expect((await p.goto(base() + path, { waitUntil: 'load' }))?.status(), path).toBe(200);
        await whenReady(p, adapter.ready);
      }
      const n = await pageNetwork(p);
      await context.close();
      return n;
    };
    expect(await count([before, after])).toEqual(await count([after]));
  });
});
