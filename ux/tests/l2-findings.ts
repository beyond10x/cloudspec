// Regression assets of findings that the generic L2 contract does not measure, or measures only in
// part (ui-iteration-loop § 5). One test per finding and size; each failed before its fix. A module,
// not a spec: l2-layout.spec.ts registers its tests, so a finding test is named
// `ux/tests/l2-findings.ts::UXF-nnn` in its record and runs in that spec.
//
// One page load serves L2 and every check of a page: the checks of one page and site theme (`check`,
// and `checkThemes` for one that reads every system theme) run in one worker, in order (a describe of
// mode default), on one page per system theme. A page that takes no theme from its address is a page
// of L2: its checks of a system theme follow L2's test of that page and theme in the same describe
// (`registerAfterL2`) and read the page that test loaded and measured (`adopt`), in the worker's page
// of the theme (`Tabs`, env.ts); a check that reads every theme follows the last of them. The other
// pages (a theme chosen through the address) are loaded once at the first size their checks name
// (`registerFindings`). Before each check the page is resized to the check's size if it differs (as L2
// measures its second size) and scrolled to the top; after L2 the checks at the size L2 left come
// first. A check leaves the page as it found it. A failed test ends its worker, and the next check of
// the page loads it again.

import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import type { Browser, Page } from '@playwright/test';
import { adapter } from '../adapter.ts';
import { afterFrames, checkAlwaysVisible, frameOverflows, loadFrames, measureOverflow, whenReady } from '../core/layout.ts';
import type { Baseline } from '../core/ratchet.ts';
import { runScreenOnly } from '../core/screen-only.ts';
import { SCENARIOS, UX, base, expect, test, type Tabs } from './env.ts';

const GALLERY = '/cloudspec/docs/architectures';
const EMBEDDING = [GALLERY, '/cloudspec/', '/cloudspec/docs/getting-started'];

/**
 * The page at its size and theme, loaded and hydrated, its fonts in and the frames after hydration
 * drawn (the site fits its layout in animation frames), its frames loaded; `cpuSlowdown` runs its
 * scripts that many times slower. In the worker's page of the theme (`tabs`) when given and the
 * page takes no theme from its address and runs at full speed; else in a context of its own.
 */
async function open(browser: Browser, path: string, width: number, height: number, theme = 'light', siteTheme?: string, cpuSlowdown?: number, tabs?: Tabs): Promise<Page> {
  const shared = tabs && !siteTheme && !cpuSlowdown;
  const page = shared
    ? await tabs.at(theme, { width, height })
    : await (await browser.newContext({ viewport: { width, height }, colorScheme: theme as 'light' | 'dark', reducedMotion: 'reduce' })).newPage();
  const context = page.context();
  if (cpuSlowdown) await (await context.newCDPSession(page)).send('Emulation.setCPUThrottlingRate', { rate: cpuSlowdown });
  // The site takes a chosen theme from its query, as from its own toggle (Docusaurus docusaurus-theme).
  const query = siteTheme ? `?docusaurus-theme=${siteTheme}` : '';
  const resp = await page.goto(base() + path + query, { waitUntil: 'load' });
  expect(resp?.status(), `${path} is served`).toBe(200);
  const { frames } = await whenReady(page, adapter.ready, undefined, 4);
  if (frames) await loadFrames(page);
  return page;
}

const gating = adapter.viewports.gating;

/** Where a check reads: the page, the size of the screen, the system's theme and the theme chosen on the site. */
interface At {
  path: string;
  width: number;
  height: number;
  theme?: string;
  siteTheme?: string;
}

/** The page of the group in a system theme, at the size of the check and at its top. */
type PageIn = (theme: string) => Promise<Page>;

interface PageGroup {
  path: string;
  siteTheme?: string;
  /** Each check with the system themes it reads. */
  checks: { title: string; width: number; height: number; themes: string[]; run: (pageIn: PageIn) => Promise<void> }[];
}

const groups = new Map<string, PageGroup>();

const keyOf = (path: string, siteTheme?: string) => `${path}|${siteTheme ?? ''}`;

function addCheck(title: string, at: At, themes: string[], run: (pageIn: PageIn) => Promise<void>): void {
  for (const t of themes) if (!adapter.themes.includes(t)) throw new Error(`${title}: system theme ${t} is not one of the adapter's`);
  const key = keyOf(at.path, at.siteTheme);
  let g = groups.get(key);
  if (!g) {
    g = { path: at.path, siteTheme: at.siteTheme, checks: [] };
    groups.set(key, g);
  }
  g.checks.push({ title, width: at.width, height: at.height, themes, run });
}

/** A test that reads the page at `at` (system theme light unless named), on the page its group loaded once. */
function check(title: string, at: At, body: (page: Page) => Promise<void>): void {
  const theme = at.theme ?? 'light';
  addCheck(title, at, [theme], async (pageIn) => body(await pageIn(theme)));
}

/** A test that reads the page at `at` in every system theme the adapter names, each page loaded once for its group. */
function checkThemes(title: string, at: At, body: (pageIn: PageIn) => Promise<void>): void {
  addCheck(title, at, adapter.themes, body);
}

/** The paths L2 loads, one test per path and system theme. */
const L2_PATHS = new Set(SCENARIOS.filter((s) => s.page).map((s) => s.page!.path));

/** Whether a group reads the pages of L2: no theme chosen through the address, a path L2 loads. */
const afterL2 = (g: PageGroup) => !g.siteTheme && L2_PATHS.has(g.path);

/** The pages the checks of one group share in this worker, one per system theme. */
let held: { key: string; pages: Map<string, Page>; tabs: Tabs } | null = null;

/** Close the group's own contexts; the worker's pages (`tabs`) stay open for the next test. */
export async function release(): Promise<void> {
  for (const page of held?.pages.values() ?? []) if (!held!.tabs.has(page)) await page.context().close();
  held = null;
}

async function hold(tabs: Tabs, key: string): Promise<NonNullable<typeof held>> {
  if (held?.key !== key) {
    await release();
    held = { key, pages: new Map(), tabs };
  }
  return held;
}

/** L2's test of `path` in `theme` loaded and measured `page`, the worker's page of the theme: the checks of the page that follow it read it. */
export async function adopt(tabs: Tabs, path: string, theme: string, page: Page): Promise<void> {
  (await hold(tabs, keyOf(path))).pages.set(theme, page);
}

/** The path of an address without its query, hash and trailing slash. */
const pathOf = (url: string) => new URL(url).pathname.replace(/\/$/, '');

async function sharedPage(browser: Browser, tabs: Tabs, key: string, g: PageGroup, theme: string, width: number, height: number): Promise<Page> {
  const h = await hold(tabs, key);
  let page = h.pages.get(theme);
  // A page that holds another address now (no test of this group has navigated it, so this is a guard) is loaded again.
  if (page && (page.isClosed() || pathOf(page.url()) !== pathOf(base() + g.path))) page = undefined;
  if (!page) {
    page = await open(browser, g.path, width, height, theme, g.siteTheme, undefined, tabs);
    h.pages.set(theme, page);
    return page;
  }
  const size = page.viewportSize();
  const resized = size?.width !== width || size?.height !== height;
  if (resized) await page.setViewportSize({ width, height });
  // Resized, the page fits its layout in the frames it draws next; then it is scrolled to its top.
  const frames = await afterFrames(page, resized ? 4 : 0, true);
  if (frames) {
    if (resized) await loadFrames(page, 100);
    await page.evaluate(() => window.scrollTo(0, 0));
  }
  return page;
}

const rank = (w: number, h: number) => {
  const i = gating.findIndex((v) => v.width === w && v.height === h);
  return i < 0 ? gating.length : i;
};

/** The tests of `checks` of group `key`, the checks of each size together: first those at `first` if given, then in the order of the gating sizes. */
function registerTests(key: string, g: PageGroup, checks: PageGroup['checks'], first?: { width: number; height: number }): void {
  const at = (c: PageGroup['checks'][number]) => (first && c.width === first.width && c.height === first.height ? -1 : rank(c.width, c.height));
  const ordered = checks.map((c, i) => ({ c, i })).sort((a, b) => at(a.c) - at(b.c) || a.i - b.i);
  for (const { c } of ordered) test(c.title, async ({ browser, tabs }) => c.run((theme) => sharedPage(browser, tabs, key, g, theme, c.width, c.height)));
}

/** Whether a check of the page reads L2's page of `path`: the describe of L2's tests of the path then holds them. */
export function readsAfterL2(path: string): boolean {
  const g = groups.get(keyOf(path));
  return !!g && afterL2(g);
}

/**
 * Inside the describe of `path` (`readsAfterL2`), right after L2's test of the path in `theme`, which
 * left the page at `leftAt`: the tests of the checks whose last system theme (in the adapter's order)
 * is `theme`.
 */
export function registerAfterL2(path: string, theme: string, leftAt: { width: number; height: number }): void {
  const key = keyOf(path);
  const g = groups.get(key);
  if (!g || !afterL2(g)) return;
  const last = (c: PageGroup['checks'][number]) => adapter.themes[Math.max(...c.themes.map((t) => adapter.themes.indexOf(t)))];
  registerTests(key, g, g.checks.filter((c) => last(c) === theme), leftAt);
}

/** The tests of every group that does not read L2's pages, one describe per group, and the tests with a context of their own. */
export function registerFindings(): void {
  for (const [key, g] of groups) {
    if (afterL2(g)) continue;
    test.describe(g.path + (g.siteTheme ? ` (site theme ${g.siteTheme})` : ''), () => {
      test.describe.configure({ mode: 'default' });
      test.afterAll(release);
      registerTests(key, g, g.checks);
    });
  }
  registerOwnContexts();
}

// UXF-001: nothing on a page that embeds drawings scrolls on its own: no pane in the page or in a
// drawing (graph view, table boxes), and no frame with a document larger than itself.
for (const path of EMBEDDING) {
  for (const vp of gating) {
    check(`UXF-001 nothing scrolls on its own on ${path} at ${vp.name}`, { path, width: vp.width, height: vp.height }, async (page) => {
      const r = await measureOverflow(page, adapter.scrollContainersAllowed);
      expect(r.frames.length, 'the page embeds a drawing').toBeGreaterThan(0);
      expect(r.scrollContainers.filter((c) => !c.allowed).map((c) => `${c.axis} ${c.in} ${c.desc}`), 'scroll containers').toEqual([]);
      expect(r.frames.filter(frameOverflows).map((f) => `${f.src} ${f.width}x${f.height} holds ${f.docWidth}x${f.docHeight}`), 'frames that scroll or cut off').toEqual([]);
    });
  }
}

// UXF-002: every drawing of the gallery takes the full width of the text column and its full height:
// the frame is as wide as the column, as high as its document, and the graph fits inside it.
for (const vp of gating) {
  check(`UXF-002 every drawing takes the column's width and its own height at ${vp.name}`, { path: GALLERY, width: vp.width, height: vp.height }, async (page) => {
    const bad = await page.evaluate(() => {
      const out: string[] = [];
      const frames = [...document.querySelectorAll('iframe')];
      if (frames.length === 0) out.push('no frame');
      for (const f of frames) {
        const col = f.closest('.markdown') ?? f.parentElement!;
        const cr = col.getBoundingClientRect();
        const cs = getComputedStyle(col);
        const inner = cr.width - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight);
        const r = f.getBoundingClientRect();
        const src = f.getAttribute('src');
        if (Math.abs(r.width - inner) > 1) out.push(`${src}: ${Math.round(r.width)} wide in a column of ${Math.round(inner)}`);
        const d = f.contentDocument!;
        // The height of what the document holds: its body with its margins (scrollHeight is never
        // less than the frame, so a frame taller than its drawing would pass).
        const bs = getComputedStyle(d.body);
        const h = Math.ceil(d.body.getBoundingClientRect().height + parseFloat(bs.marginTop) + parseFloat(bs.marginBottom));
        if (Math.abs(r.height - h) > 2) out.push(`${src}: ${Math.round(r.height)} high for a drawing of ${h}`);
        const svg = d.querySelector('svg.graph');
        if (svg && svg.getBoundingClientRect().right > d.documentElement.clientWidth + 1)
          out.push(`${src}: graph ends at ${Math.round(svg.getBoundingClientRect().right)} in ${d.documentElement.clientWidth}`);
      }
      return out;
    });
    expect(bad).toEqual([]);
  });
}

// UXF-003: one spacing scale, no card in a card. The frame draws no box of its own, a drawing's cards
// line up with the text column, and inside each card the heading, the body and the table start at
// one inner padding, every padding a step of the site's own scale (the --b10x-space-* tokens).
for (const vp of gating) {
  check(`UXF-003 drawings sit on the page's spacing scale at ${vp.name}`, { path: GALLERY, width: vp.width, height: vp.height }, async (page) => {
    const bad = await page.evaluate(() => {
      const out: string[] = [];
      const probe = document.createElement('div');
      document.body.append(probe);
      const scale = [0];
      for (let i = 1; i <= 7; i++) {
        probe.style.padding = `var(--b10x-space-${i})`;
        scale.push(parseFloat(getComputedStyle(probe).paddingTop));
      }
      probe.remove();
      if (scale.some((v) => !(v >= 0))) out.push(`no spacing scale on the site: ${scale}`);
      const onScale = (v: number) => scale.some((s) => Math.abs(s - v) < 0.2);
      for (const f of document.querySelectorAll('iframe')) {
        const src = f.getAttribute('src');
        const fs = getComputedStyle(f);
        for (const side of ['Top', 'Right', 'Bottom', 'Left'] as const) {
          const b = parseFloat(fs.getPropertyValue(`border-${side.toLowerCase()}-width`));
          const p = parseFloat(fs.getPropertyValue(`padding-${side.toLowerCase()}`));
          if (b !== 0 || p !== 0) out.push(`${src}: frame border ${b} padding ${p} on ${side}`);
        }
        if (fs.boxShadow !== 'none') out.push(`${src}: frame shadow ${fs.boxShadow}`);
        const d = f.contentDocument!;
        const w = d.documentElement.clientWidth;
        const cards = [...d.querySelectorAll('.card')].filter((c) => (c as HTMLElement).offsetParent !== null);
        for (const c of cards) {
          const r = c.getBoundingClientRect();
          if (Math.abs(r.left) > 1 || Math.abs(r.right - w) > 1) out.push(`${src}: a card spans ${Math.round(r.left)}..${Math.round(r.right)} of 0..${w}`);
          const head = c.querySelector(':scope > .card-head h2');
          const pads: Record<string, number> = {};
          if (head) pads.head = head.getBoundingClientRect().left - r.left;
          const body = c.querySelector(':scope > .card-body');
          if (body) pads.body = parseFloat(getComputedStyle(body).paddingLeft);
          const cell = c.querySelector(':scope > .table-wrap table tr > :first-child');
          if (cell) {
            const range = d.createRange();
            range.selectNodeContents(cell);
            pads.table = range.getBoundingClientRect().left - r.left;
          }
          const values = Object.values(pads).map((v) => Math.round(v));
          if (new Set(values).size > 1) out.push(`${src}: inner paddings differ in a card: ${JSON.stringify(pads)}`);
          for (const el of [c.querySelector(':scope > .card-head'), body, c.querySelector(':scope > .table-wrap')]) {
            if (!el) continue;
            const s = getComputedStyle(el);
            for (const p of [s.paddingTop, s.paddingRight, s.paddingBottom, s.paddingLeft]) {
              const v = parseFloat(p);
              if (!onScale(v)) out.push(`${src}: padding ${v} of ${el.className} is off the scale`);
            }
          }
        }
      }
      return [...new Set(out)];
    });
    expect(bad).toEqual([]);
  });
}

// UXF-004: a drawing follows the theme the reader chose on the site, not the system's, and shows no
// theme switch of its own.
for (const [system, chosen] of [['light', 'dark'], ['dark', 'light']] as const) {
  check(`UXF-004 a drawing follows the site's ${chosen} theme on a ${system} system`, { path: GALLERY, width: 1440, height: 900, theme: system, siteTheme: chosen }, async (page) => {
    expect(await page.evaluate(() => document.documentElement.getAttribute('data-theme'))).toBe(chosen);
    const frames = await page.evaluate(() =>
      [...document.querySelectorAll('iframe')].map((f) => {
        const d = f.contentDocument!;
        const sw = d.querySelector('.segmented');
        return {
          src: f.getAttribute('src'),
          scheme: getComputedStyle(d.documentElement).colorScheme,
          switch: !!sw && (sw as HTMLElement).offsetParent !== null,
        };
      }),
    );
    expect(frames.length).toBeGreaterThan(0);
    expect(frames.filter((f) => f.scheme !== chosen || f.switch)).toEqual([]);
  });
}

// UXF-005: a drawing on the gallery does not repeat the heading and summary written above it.
check('UXF-005 a drawing does not repeat the heading and summary above it', { path: GALLERY, width: 1440, height: 900 }, async (page) => {
  const shown = await page.evaluate(() =>
    [...document.querySelectorAll('iframe')].flatMap((f) => {
      const d = f.contentDocument!;
      return [...d.querySelectorAll('header.top h1, header.top .summary')]
        .filter((e) => (e as HTMLElement).offsetParent !== null)
        .map((e) => `${f.getAttribute('src')}: ${e.tagName.toLowerCase()}`);
    }),
  );
  expect(shown).toEqual([]);
});

// UXF-006: the gallery links every drawing from its first screen, so a reader reaches one far down in
// one action instead of scrolling past the drawings above it.
for (const vp of gating) {
  check(`UXF-006 the first screen of the gallery links every drawing at ${vp.name}`, { path: GALLERY, width: vp.width, height: vp.height }, async (page) => {
    const missing = await page.evaluate(() => {
      const ids = [...document.querySelectorAll('.markdown h2[id]')].map((h) => h.id);
      const inView = (a: Element) => {
        const r = a.getBoundingClientRect();
        return r.height > 0 && r.top >= 0 && r.bottom <= window.innerHeight;
      };
      const linked = new Set([...document.querySelectorAll('main a[href*="#"]')].filter(inView).map((a) => a.getAttribute('href')!.split('#')[1]));
      return ids.length === 0 ? ['no drawing'] : ids.filter((id) => !linked.has(id));
    });
    expect(missing).toEqual([]);
  });
}

// UXF-007: no table of a docs page scrolls sideways: every table fits its column, long identifiers
// wrap inside their cells.
const TABLE_PAGES = ['/cloudspec/docs/blocks/1-contracts', '/cloudspec/docs/blocks/5-workloads', '/cloudspec/docs/blocks/11-translation', '/cloudspec/docs/cli'];
for (const path of TABLE_PAGES) {
  for (const vp of gating) {
    check(`UXF-007 no table scrolls sideways on ${path} at ${vp.name}`, { path, width: vp.width, height: vp.height }, async (page) => {
      const r = await measureOverflow(page, adapter.scrollContainersAllowed);
      expect(r.scrollContainers.filter((c) => !c.allowed).map((c) => `${c.axis} ${c.desc} ${c.scroll} in ${c.client}`)).toEqual([]);
      expect(r.overflow).toEqual([]);
    });
  }
}

// UXF-008: at the bottom of a page, where the footer shows, the docs sidebar is not cut off: since
// UXF-011 it is reachable without a nested scroll (the adapter's reach page-scroll), in view when it
// fits the screen and in the page above otherwise.
const SIDEBAR_PAGES = ['/cloudspec/docs/cli', '/cloudspec/docs/architectures', '/cloudspec/docs/blocks/6-platform', '/cloudspec/docs/layers/workloads'];
for (const path of SIDEBAR_PAGES) {
  for (const vp of gating) {
    check(`UXF-008 the sidebar is reachable at the bottom of ${path} at ${vp.name}`, { path, width: vp.width, height: vp.height }, async (page) => {
      await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
      await page.waitForTimeout(100);
      const sidebar = adapter.alwaysVisible.find((a) => a.name === 'sidebar')!;
      const [v] = await checkAlwaysVisible(page, [sidebar], path);
      expect(`${v.status} ${JSON.stringify(v.box)}`).toMatch(/^ok /);
      const footer = await page.locator('footer').first().boundingBox();
      expect(footer, 'the footer is in view at the bottom').not.toBeNull();
    });
  }
}

// UXF-009: no two pages carry one label in the docs sidebar or the page: a building-block page and the format page
// of its layer are told apart by their names.
for (const path of ['/cloudspec/docs/blocks', '/cloudspec/docs/blocks/6-platform', '/cloudspec/docs/blocks/5-workloads']) {
  check(`UXF-009 no two pages share a label in the sidebar and the page on ${path}`, { path, width: 1440, height: 900 }, async (page) => {
    expect(await page.evaluate(sharedLabels)).toEqual([]);
  });
}

/** Runs in the page: each label that names more than one page in the docs sidebar and the page. */
function sharedLabels(): string[] {
  const by = new Map<string, Set<string>>();
  for (const a of document.querySelectorAll('nav[aria-label="Docs sidebar"] a.menu__link[href], .markdown a[href]')) {
    // A category without a page of its own links "#" once the page has hydrated; it names no page.
    if (a.getAttribute('href') === '#') continue;
    const label = (a.textContent ?? '').trim();
    const href = new URL((a as HTMLAnchorElement).href).pathname;
    if (!by.has(label)) by.set(label, new Set());
    by.get(label)!.add(href);
  }
  return [...by].filter(([, hrefs]) => hrefs.size > 1).map(([label, hrefs]) => `${label}: ${[...hrefs].join(', ')}`);
}

// UXF-010: a docs page opens with its title and lede on the page, not in a box of their own, and its
// first paragraph does not say the lede again.
const HEADER_PAGES = ['/cloudspec/docs/blocks/6-platform', '/cloudspec/docs/layers/workloads', '/cloudspec/docs/cli'];
for (const path of HEADER_PAGES) {
  for (const vp of gating) {
    check(`UXF-010 the page header draws no box and the lede is said once on ${path} at ${vp.name}`, { path, width: vp.width, height: vp.height }, async (page) => {
      const bad = await page.evaluate(() => {
        const out: string[] = [];
        const h = document.querySelector('.b10x-doc-header');
        if (!h) return ['no page header'];
        const s = getComputedStyle(h);
        for (const side of ['top', 'right', 'bottom', 'left']) {
          if (parseFloat(s.getPropertyValue(`border-${side}-width`)) !== 0) out.push(`border ${side}`);
          if (parseFloat(s.getPropertyValue(`padding-${side}`)) !== 0) out.push(`padding ${side} ${s.getPropertyValue(`padding-${side}`)}`);
        }
        if (s.boxShadow !== 'none') out.push(`shadow ${s.boxShadow}`);
        if (s.backgroundImage !== 'none') out.push('background image');
        const words = (t: string) => new Set(t.toLowerCase().split(/[^a-z0-9]+/).filter((w) => w.length > 2));
        const lede = words(h.querySelector('.b10x-doc-header__lede')?.textContent ?? '');
        const first = document.querySelector('.theme-doc-markdown > p');
        if (first && lede.size) {
          const p = words(first.textContent ?? '');
          const shared = [...lede].filter((w) => p.has(w)).length / lede.size;
          if (shared >= 0.5) out.push(`the first paragraph repeats ${Math.round(shared * 100)} % of the lede's words`);
        }
        return out;
      });
      expect(bad).toEqual([]);
    });
  }
}

// UXF-012: a table cell breaks its text only between words, and a name only between its parts (after
// `.`, `_`, `/`, `:` or `-`, at a lower-to-upper case change, inside a long hex run): no word and no
// part of a name is split inside.
const WRAP_PAGES = ['/cloudspec/docs/blocks', '/cloudspec/docs/blocks/5-workloads', '/cloudspec/docs/layers/resources', '/cloudspec/docs/layers/workload-ports', '/cloudspec/docs/layers/protocols', '/cloudspec/docs/blocks/0-protocols'];
for (const path of WRAP_PAGES) {
  for (const vp of gating) {
    check(`UXF-012 no table cell splits a word on ${path} at ${vp.name}`, { path, width: vp.width, height: vp.height }, async (page) => {
      const split = await page.evaluate(() => {
        const out: string[] = [];
        // Lines of a range: its rects grouped by their middle (code and text of one line differ by a few px).
        const lines = (range: Range) => {
          const mids = [...range.getClientRects()].filter((r) => r.width > 0).map((r) => r.top + r.height / 2).sort((x, y) => x - y);
          return mids.filter((m, i) => i === 0 || m - mids[i - 1] > 6).length;
        };
        // An inline code span stays inline: no code block inside a cell.
        for (const b of document.querySelectorAll('.markdown table :is(td, th) :is(pre, [class*="codeBlock"])')) out.push(`a code block in a cell: ${(b.textContent ?? '').slice(0, 30)}`);
        // Where a word may break: before an inner dot, after a run of _ / : -, between a lower-case
        // letter or digit and an upper-case letter, and every 8 characters of a run of 16 or more hex digits.
        const breaks = (w: string) => {
          const at = new Set<number>();
          for (const m of w.matchAll(/\.+(?=\w)/g)) at.add(m.index!);
          for (const m of w.matchAll(/[_/:-]+/g)) at.add(m.index! + m[0].length);
          for (const m of w.matchAll(/[a-z0-9](?=[A-Z])/g)) at.add(m.index! + 1);
          for (const m of w.matchAll(/[0-9a-f]{16,}/g)) for (let i = 8; i < m[0].length; i += 8) at.add(m.index! + i);
          return [...at].filter((i) => i > 0 && i < w.length).sort((a, b) => a - b);
        };
        for (const cell of document.querySelectorAll(".markdown table td, .markdown table th")) {
          // The text of the cell across its nodes, and where each character lies.
          const nodes: { node: Text; from: number }[] = [];
          let text = "";
          const walker = document.createTreeWalker(cell, NodeFilter.SHOW_TEXT);
          for (let n = walker.nextNode(); n; n = walker.nextNode()) {
            nodes.push({ node: n as Text, from: text.length });
            text += n.textContent ?? "";
          }
          const at = (i: number, end: boolean): [Text, number] => {
            for (let k = nodes.length - 1; k >= 0; k--) {
              const { node, from } = nodes[k];
              if (end ? from < i : from <= i) return [node, i - from];
            }
            return [nodes[0].node, 0];
          };
          for (const m of text.matchAll(/\S+/g)) {
            const cuts = [0, ...breaks(m[0]), m[0].length];
            for (let c = 0; c + 1 < cuts.length; c++) {
              const range = document.createRange();
              range.setStart(...at(m.index! + cuts[c], false));
              range.setEnd(...at(m.index! + cuts[c + 1], true));
              if (lines(range) > 1) out.push(`"${m[0].slice(cuts[c], cuts[c + 1])}" in "${m[0]}"`);
            }
          }
        }
        return [...new Set(out)];
      });
      expect(split).toEqual([]);
    });
  }
}

// UXF-014: a framed drawing paints the canvas of the page that holds it and takes its surface, text
// and font, in both themes: no box of another colour inside the page.
for (const path of EMBEDDING) {
  for (const theme of ['light', 'dark'] as const) {
    check(`UXF-014 a drawing takes the page's colours and font on ${path} in the ${theme} theme`, { path, width: 1440, height: 900, theme, siteTheme: theme }, async (page) => {
      const bad = await page.evaluate(() => {
        const out: string[] = [];
        const paint = (d: Document) => {
          for (const el of [d.body, d.documentElement]) {
            const c = getComputedStyle(el).backgroundColor;
            if (c !== 'rgba(0, 0, 0, 0)' && c !== 'transparent') return c;
          }
          return 'none';
        };
        const token = (name: string) => {
          const probe = document.createElement('div');
          probe.style.backgroundColor = `var(${name})`;
          document.body.append(probe);
          const c = getComputedStyle(probe).backgroundColor;
          probe.remove();
          return c;
        };
        const canvas = paint(document);
        const surface = token('--b10x-color-surface');
        const font = getComputedStyle(document.body).fontFamily;
        const frames = [...document.querySelectorAll('iframe')];
        if (frames.length === 0) out.push('no frame');
        for (const f of frames) {
          const d = f.contentDocument!;
          const src = f.getAttribute('src');
          if (paint(d) !== canvas) out.push(`${src}: canvas ${paint(d)} on a page of ${canvas}`);
          for (const card of d.querySelectorAll('.card'))
            if (getComputedStyle(card).backgroundColor !== surface) out.push(`${src}: card ${getComputedStyle(card).backgroundColor}, the page's surface ${surface}`);
          if (getComputedStyle(d.body).fontFamily !== font) out.push(`${src}: font ${getComputedStyle(d.body).fontFamily}`);
        }
        return out;
      });
      expect([...new Set(bad)]).toEqual([]);
    });
  }
}

// UXF-015: a flag in code (`-p`, `--coverage`) stays whole on one line, in inline code and in code
// blocks: a command never wraps right after a dash. A code block wraps at its spaces instead of
// scrolling sideways (holding every line on one line would pass the first check too).
const FLAG_PAGES = ['/cloudspec/docs/getting-started', '/cloudspec/docs/cli', '/cloudspec/docs/layers/kubernetes-manifests', '/cloudspec/docs/layers/hosts'];
for (const path of FLAG_PAGES) {
  for (const vp of gating) {
    check(`UXF-015 no flag in code wraps after its dash and no code block scrolls sideways on ${path} at ${vp.name}`, { path, width: vp.width, height: vp.height }, async (page) => {
      const split = await page.evaluate(() => {
        const out: string[] = [];
        const lines = (range: Range) => {
          const mids = [...range.getClientRects()].filter((r) => r.width > 0).map((r) => r.top + r.height / 2).sort((x, y) => x - y);
          return mids.filter((m, i) => i === 0 || m - mids[i - 1] > 6).length;
        };
        for (const code of document.querySelectorAll('.markdown code')) {
          // The text of the code across its nodes, and where each character lies.
          const nodes: { node: Text; from: number }[] = [];
          let text = '';
          const walker = document.createTreeWalker(code, NodeFilter.SHOW_TEXT);
          for (let n = walker.nextNode(); n; n = walker.nextNode()) {
            nodes.push({ node: n as Text, from: text.length });
            text += n.textContent ?? '';
          }
          const at = (i: number, end: boolean): [Text, number] => {
            for (let k = nodes.length - 1; k >= 0; k--) {
              const { node, from } = nodes[k];
              if (end ? from < i : from <= i) return [node, i - from];
            }
            return [nodes[0].node, 0];
          };
          for (const m of text.matchAll(/(?<=^|[\s[(])--?[A-Za-z][\w-]*/g)) {
            const range = document.createRange();
            range.setStart(...at(m.index!, false));
            range.setEnd(...at(m.index! + m[0].length, true));
            if (lines(range) > 1) out.push(`"${m[0]}" in "${text.trim().slice(0, 50)}"`);
          }
        }
        return [...new Set(out)];
      });
      expect(split).toEqual([]);
      const wide = await page.evaluate(() =>
        [...document.querySelectorAll<HTMLElement>('.markdown pre')]
          .filter((pre) => pre.scrollWidth > pre.clientWidth + 1)
          .map((pre) => `${pre.scrollWidth} in ${pre.clientWidth}: ${(pre.textContent ?? '').trim().slice(0, 40)}`),
      );
      expect(wide, 'code blocks that scroll sideways').toEqual([]);
    });
  }
}

// UXF-017: a name in the first column of a table stays on one line when the table has room for it;
// only a table marked as too narrow for whole names (table-fit.ts) breaks them at their parts.
const NAME_PAGES = ['/cloudspec/docs/blocks/0-protocols', '/cloudspec/docs/blocks/2-infrastructure', '/cloudspec/docs/layers/resources'];
for (const path of NAME_PAGES) {
  for (const vp of gating) {
    check(`UXF-017 the names of a table's first column are whole on ${path} at ${vp.name}`, { path, width: vp.width, height: vp.height }, async (page) => {
      const split = await page.evaluate(() => {
        const out: string[] = [];
        for (const wrap of document.querySelectorAll('.markdown .b10x-table-wrap')) {
          if (wrap.classList.contains('cloudspec-table-names') || wrap.classList.contains('cloudspec-table-tight')) continue;
          for (const cell of wrap.querySelectorAll('tbody tr > td:first-child')) {
            for (const code of cell.querySelectorAll('code')) {
              const r = [...code.getClientRects()].filter((x) => x.width > 0);
              if (r.length > 1) out.push((code.textContent ?? '').slice(0, 40));
            }
          }
        }
        return out;
      });
      expect(split).toEqual([]);
    });
  }
}

// UXF-016: a page says its summary once, in the lede: the first paragraph or list item of its body
// shares less than half of the lede's words, and the body holds more than that one block.
const ONCE_PAGES = [
  '/cloudspec/docs/layers/actors',
  '/cloudspec/docs/layers/evaluation',
  '/cloudspec/docs/layers/resources',
  '/cloudspec/docs/layers/platform',
  '/cloudspec/docs/layers/services',
  '/cloudspec/docs/layers/composition',
  '/cloudspec/docs/architectures',
  '/cloudspec/docs/blocks',
];
for (const path of ONCE_PAGES) {
  check(`UXF-016 the lede is said once on ${path}`, { path, width: 1440, height: 900 }, async (page) => {
    const bad = await page.evaluate(() => {
      const out: string[] = [];
      const words = (t: string) => new Set(t.toLowerCase().split(/[^a-z0-9]+/).filter((w) => w.length > 2));
      const lede = words(document.querySelector('.b10x-doc-header__lede')?.textContent ?? '');
      const body = [...document.querySelectorAll('.theme-doc-markdown > :is(p, ul, ol, table, h2, div, iframe)')];
      const first = body.find((e) => e.matches('p, ul, ol'));
      if (!lede.size) out.push('no lede');
      if (first && lede.size) {
        const block = first.matches('p') ? first : (first.querySelector('li') ?? first);
        const p = words(block.textContent ?? '');
        const shared = [...lede].filter((w) => p.has(w)).length / lede.size;
        if (shared >= 0.5) out.push(`the first ${block.tagName.toLowerCase()} repeats ${Math.round(shared * 100)} % of the lede's words`);
      }
      const text = body.map((e) => e.textContent ?? '').join(' ').trim();
      if (text.split(/\s+/).length < 30) out.push(`the body holds ${text.split(/\s+/).length} words`);
      return out;
    });
    expect(bad).toEqual([]);
  });
}

// UXF-018: every name in a table cell stays on one line while the table has room for whole names
// (not only those of the first column), and no cell breaks a name right after an inner dot, where
// the line would read as the end of a sentence: a dotted name breaks before its dot.
const NAME_CELL_PAGES = [
  '/cloudspec/docs/layers/resources',
  '/cloudspec/docs/layers/workload-ports',
  '/cloudspec/docs/layers/hosts',
  '/cloudspec/docs/blocks',
  '/cloudspec/docs/blocks/2-infrastructure',
  '/cloudspec/docs/blocks/9-composition',
];
for (const path of NAME_CELL_PAGES) {
  for (const vp of gating) {
    check(`UXF-018 names in table cells are whole or break before a dot on ${path} at ${vp.name}`, { path, width: vp.width, height: vp.height }, async (page) => {
      const bad = await page.evaluate(() => {
        const out: string[] = [];
        const lines = (range: Range) => {
          const mids = [...range.getClientRects()].filter((r) => r.width > 0).map((r) => r.top + r.height / 2).sort((x, y) => x - y);
          return mids.filter((m, i) => i === 0 || m - mids[i - 1] > 6).length;
        };
        for (const wrap of document.querySelectorAll('.markdown .b10x-table-wrap')) {
          if (wrap.classList.contains('cloudspec-table-tight')) continue;
          const whole = !wrap.classList.contains('cloudspec-table-names');
          for (const cell of wrap.querySelectorAll('tbody td')) {
            if (whole)
              for (const code of cell.querySelectorAll('code'))
                if ([...code.getClientRects()].filter((x) => x.width > 0).length > 1) out.push(`split: ${(code.textContent ?? '').slice(0, 40)}`);
            const walker = document.createTreeWalker(cell, NodeFilter.SHOW_TEXT);
            const nodes: Text[] = [];
            for (let n = walker.nextNode(); n; n = walker.nextNode()) nodes.push(n as Text);
            for (let k = 0; k < nodes.length; k++) {
              const t = nodes[k].textContent ?? '';
              for (let i = 0; i < t.length; i++) {
                if (t[i] !== '.') continue;
                // The character after the dot, in this text node or the next one (a <wbr> splits them).
                let next: [Text, number] | null = i + 1 < t.length ? [nodes[k], i + 1] : null;
                if (!next) for (let j = k + 1; j < nodes.length && !next; j++) if ((nodes[j].textContent ?? '').length) next = [nodes[j], 0];
                if (!next || !/\w/.test((next[0].textContent ?? '')[next[1]])) continue;
                const range = document.createRange();
                range.setStart(nodes[k], i);
                range.setEnd(next[0], next[1] + 1);
                if (lines(range) > 1) out.push(`after a dot: ${t.slice(Math.max(0, i - 20), i + 1)}`);
              }
            }
          }
        }
        return [...new Set(out)];
      });
      expect(bad).toEqual([]);
    });
  }
}

// UXF-020: a format page links the building-block page of its layer in its first screen.
const BLOCK_LINKS: [string, string][] = [
  ['/cloudspec/docs/layers/platform', '/cloudspec/docs/blocks/6-platform'],
  ['/cloudspec/docs/layers/services', '/cloudspec/docs/blocks/8-services'],
  ['/cloudspec/docs/layers/actors', '/cloudspec/docs/blocks/13-actors'],
  ['/cloudspec/docs/layers/workloads', '/cloudspec/docs/blocks/5-workloads'],
  ['/cloudspec/docs/layers/infrastructure', '/cloudspec/docs/blocks/3-scope'],
];
for (const [path, target] of BLOCK_LINKS) {
  check(`UXF-020 ${path} links ${target} in its first screen`, { path, width: 1440, height: 900 }, async (page) => {
    const found = await page.evaluate((t) => {
      return [...document.querySelectorAll<HTMLAnchorElement>('.markdown a')].some((a) => {
        const r = a.getBoundingClientRect();
        return new URL(a.href).pathname === t && r.top >= 0 && r.bottom <= innerHeight && r.width > 0;
      });
    }, target);
    expect(found, `a link to ${target} in view`).toBe(true);
  });
}

// UXF-011: only the page scrolls. Neither navigation column, the docs sidebar nor the table of
// contents, is a scroll container of its own, nor lies in one: no element of the column or around it
// scrolls on its own. A column pinned to the screen (fixed or sticky) fits below the navbar, so a
// pinned column never hides links that only its own scroll would reach. Measured in both themes at the
// size (the page as loaded, or resized to it), and again after the screen grew so that every column
// fits and shrank back to its size. The pages: the four whose table of contents scrolled, and
// Commands, whose sidebar is the longest. L2 holds every page to gate 1 and to the reach of the
// sidebar.
const COLUMN_PAGES = [
  '/cloudspec/docs/blocks/1-contracts',
  '/cloudspec/docs/blocks/6-platform',
  '/cloudspec/docs/boundary',
  '/cloudspec/docs/platform-ports',
  '/cloudspec/docs/cli',
];
const COLUMNS = { sidebar: 'nav[aria-label="Docs sidebar"]', 'table of contents': '.theme-doc-toc-desktop' };

function columnProblems(columns: Record<string, string>): { out: string[]; seen: string[] } {
  const out: string[] = [];
  const seen: string[] = [];
  const scrolls = (v: string) => v === 'auto' || v === 'scroll';
  const navbar = document.querySelector<HTMLElement>('.navbar')?.offsetHeight ?? 0;
  for (const [name, css] of Object.entries(columns)) {
    const column = document.querySelector<HTMLElement>(css);
    if (!column || column.clientHeight === 0) continue;
    seen.push(name);
    const around: HTMLElement[] = [];
    for (let a: HTMLElement | null = column; a && a !== document.body; a = a.parentElement) around.push(a);
    for (const el of [...around, ...column.querySelectorAll<HTMLElement>('*')]) {
      const cs = getComputedStyle(el);
      if (scrolls(cs.overflowY) && el.scrollHeight > el.clientHeight + 1)
        out.push(`${name}: ${el.tagName.toLowerCase()}.${[...el.classList].slice(0, 2).join('.')} scrolls ${el.scrollHeight} in ${el.clientHeight}`);
    }
    const pinned = around.find((a) => ['fixed', 'sticky'].includes(getComputedStyle(a).position));
    if (pinned) {
      const links = [...column.querySelectorAll('a')].map((a) => a.getBoundingClientRect()).filter((r) => r.height > 0);
      const height = links.length ? Math.max(...links.map((r) => r.bottom)) - Math.min(...links.map((r) => r.top)) : 0;
      if (height > innerHeight - navbar + 0.5) out.push(`${name}: pinned (${getComputedStyle(pinned).position}) with links ${Math.round(height)} high below a navbar of ${navbar} on a screen ${innerHeight} high`);
    }
  }
  return { out, seen };
}

for (const path of COLUMN_PAGES) {
  for (const vp of gating) {
    checkThemes(`UXF-011 neither navigation column scrolls on its own on ${path} at ${vp.name}`, { path, width: vp.width, height: vp.height }, async (pageIn) => {
      const problems: string[] = [];
      for (const theme of adapter.themes) {
        const page = await pageIn(theme);
        const loaded = await page.evaluate(columnProblems, COLUMNS);
        expect(loaded.seen, `the sidebar is on ${path}`).toContain('sidebar');
        problems.push(...loaded.out.map((p) => `${theme} at its size: ${p}`));
        await page.setViewportSize({ width: vp.width, height: 4000 });
        await afterFrames(page);
        await page.setViewportSize({ width: vp.width, height: vp.height });
        await afterFrames(page);
        const resized = await page.evaluate(columnProblems, COLUMNS);
        problems.push(...resized.out.map((p) => `${theme} after a resize: ${p}`));
      }
      expect(problems).toEqual([]);
    });
  }
}

/** The tests that open a context of their own: a CPU slowed down, a click through the site, rows added to a page. */
function registerOwnContexts(): void {
  // UXF-024: a check reads the page as the reader uses it, hydrated, however slow the machine. Docusaurus
  // renders a sidebar category without a page of its own with the link of its first page until the page
  // hydrates ("Workloads" links /docs/layers/workloads) and with "#" after, so a check that read the page
  // before hydration gave another answer under load (here, unloaded, it hydrated about 280 ms after `load`,
  // the check read at 250 ms). The browser runs the page's scripts 8 times slower (hydrated about 1.1 s
  // after `load`), and the page `open` returns is hydrated and passes UXF-009.
  test('UXF-024 a check reads the hydrated page on a CPU 8 times slower: UXF-009 on /cloudspec/docs/blocks', async ({ browser }) => {
    const page = await open(browser, '/cloudspec/docs/blocks', 1440, 900, 'light', undefined, 8);
    expect(await page.locator(adapter.ready).count(), 'the page is hydrated when open returns').toBe(1);
    expect(await page.evaluate(sharedLabels)).toEqual([]);
    await page.context().close();
  });

  // UXF-025: the "Secrets" link of the index of Building blocks opens its page with the heading Secrets
  // in view at 1440x900. It landed scrolled past it: Docusaurus scrolled the heading into view, then
  // website/src/table-fit.ts fitted the tables above it, the page grew 2258 px shorter and the heading
  // lay 583 px above the screen. Secrets is the last block of layer 6, so it lies on whichever page of
  // the layer comes last (6-platform, 6-platform-2, ...), below the tables of the blocks before it.
  test('UXF-025 the Secrets link on /cloudspec/docs/blocks lands with #secrets in view at 1440x900', async ({ browser }) => {
    const page = await open(browser, '/cloudspec/docs/blocks', 1440, 900);
    await page.locator('.markdown a[href*="/6-platform"][href$="#secrets"]').first().click();
    await page.waitForURL(/\/6-platform(-[0-9]+)?#secrets$/);
    await page.waitForTimeout(adapter.settleMs);
    await loadFrames(page);
    const at = await page.evaluate(() => {
      const r = document.getElementById('secrets')!.getBoundingClientRect();
      return { top: Math.round(r.top), bottom: Math.round(r.bottom), height: innerHeight, scrollY: Math.round(scrollY) };
    });
    expect(at.top >= 0 && at.bottom <= at.height, `#secrets at ${at.top}..${at.bottom} in a viewport ${at.height} high (scrollY ${at.scrollY})`).toBe(true);
    await page.context().close();
  });

  // UXF-026: the screen-only user reaches a rule's row on /cloudspec/docs/cli at a cost that does not
  // grow with the rule table. It scrolled down the table one PageDown per screen of rows, so each new
  // rule before part_block_removed could cost one action more. In the browser 30 rows are added to the
  // rule table, sorted where a family `dummy` goes, before the bot of L3 runs the card
  // task-rule-part-block: its actions, looks and steps are those of ux/baseline.json, which the ratchet
  // holds to the run of L3 on the page as it is built.
  test('UXF-026 a rule row costs the screen-only user as much with 30 more rules in the table', async ({ browser }) => {
    const name = 'task-rule-part-block';
    const task = SCENARIOS.find((s) => s.name === name)?.task;
    if (!task) throw new Error(`no task card ${name}`);
    const vp = gating.find((v) => v.name === adapter.screenOnly.viewport)!;
    const context = await browser.newContext({
      viewport: { width: vp.width, height: vp.height },
      colorScheme: adapter.screenOnly.theme as 'light' | 'dark',
      reducedMotion: 'reduce',
    });
    await context.addInitScript(addRules, { family: 'dummy', count: 30 });
    const page = await context.newPage();
    const result = await runScreenOnly(page, task.card, task.truth, {
      base: base(),
      primary: adapter.primaryRegion,
      hubWords: adapter.hubWords,
      maxActions: adapter.screenOnly.maxActions,
      maxScrolls: adapter.screenOnly.maxScrolls,
      settleMs: adapter.settleMs,
      ready: adapter.ready,
    });
    const added = await page.evaluate(() => document.querySelectorAll('tr[data-added-rule]').length);
    await context.close();
    const trace = result.trace.map((s) => `${s.action} -> ${s.url}`).join(' | ');
    expect(added, `rows added to the rule table (${trace})`).toBe(30);
    expect(result.reached, `${result.reason ?? ''} (${trace})`).toBe(true);
    const want = (JSON.parse(readFileSync(resolve(UX, adapter.dirs.baseline), 'utf8')) as Baseline).scenarios[name];
    expect(
      { actions: result.actions, looks: result.looks, steps: result.steps },
      `the counts of ${name} in ux/baseline.json (${trace})`,
    ).toEqual({ actions: want['screen_only.actions'].value, looks: want['screen_only.looks'].value, steps: want['screen_only.steps'].value });
  });
}

/**
 * Runs in the page: whenever the rule table of the command page (header `rule`, `refused when`) is in
 * the document without them, `count` rows `<family>_NN` are put into it before the first rule that
 * sorts after the family, each with an anchor `rule-<name>` as the page gives its rows and no link.
 */
function addRules({ family, count }: { family: string; count: number }): void {
  const add = () => {
    if (document.documentElement?.getAttribute('data-has-hydrated') !== 'true') return;
    for (const table of document.querySelectorAll('.markdown table')) {
      const head = [...table.querySelectorAll('thead th')].map((th) => (th.textContent ?? '').trim());
      if (head[0] !== 'rule' || head[1] !== 'refused when' || table.querySelector('tr[data-added-rule]')) continue;
      const rows = [...table.querySelectorAll('tbody tr')];
      const next = rows.find((tr) => (tr.querySelector('td code')?.textContent ?? '').replace(/\s/g, '') > family + '_');
      if (!next) continue;
      for (let i = 1; i <= count; i++) {
        const rule = `${family}_${String(i).padStart(2, '0')}`;
        const tr = next.cloneNode(false) as HTMLElement;
        tr.setAttribute('data-added-rule', '');
        const cells = [...next.children].map((td) => td.cloneNode(false) as HTMLElement);
        const anchor = document.createElement('a');
        anchor.id = `rule-${rule}`;
        const code = document.createElement('code');
        code.textContent = rule;
        cells[0].append(anchor, code);
        cells[1].textContent = 'a row the test adds to the table';
        cells[2].textContent = `${rule}.yaml`;
        tr.append(...cells);
        next.before(tr);
      }
    }
  };
  new MutationObserver(add).observe(document, { childList: true, subtree: true, attributes: true, attributeFilter: ['data-has-hydrated'] });
}
