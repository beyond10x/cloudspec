// Regression assets of findings that the generic L2 contract does not measure, or measures only in
// part (ui-iteration-loop § 5). One test per finding and size; each failed before its fix.

import { test, expect, type Browser, type Page } from '@playwright/test';
import { adapter } from '../adapter.ts';
import { checkAlwaysVisible, frameOverflows, loadFrames, measureOverflow } from '../core/layout.ts';
import { base, hermetic } from './env.ts';

const GALLERY = '/cloudspec/docs/architectures';
const EMBEDDING = [GALLERY, '/cloudspec/', '/cloudspec/docs/getting-started'];

async function open(browser: Browser, path: string, width: number, height: number, theme = 'light', siteTheme?: string): Promise<Page> {
  const context = await browser.newContext({ viewport: { width, height }, colorScheme: theme as 'light' | 'dark', reducedMotion: 'reduce' });
  await hermetic(context);
  const page = await context.newPage();
  // The site takes a chosen theme from its query, as from its own toggle (Docusaurus docusaurus-theme).
  const query = siteTheme ? `?docusaurus-theme=${siteTheme}` : '';
  const resp = await page.goto(base() + path + query, { waitUntil: 'load' });
  expect(resp?.status(), `${path} is served`).toBe(200);
  await page.waitForTimeout(adapter.settleMs);
  await loadFrames(page);
  return page;
}

const gating = adapter.viewports.gating;

// UXF-001: nothing on a page that embeds drawings scrolls on its own: no pane in the page or in a
// drawing (graph view, table boxes), and no frame with a document larger than itself.
for (const path of EMBEDDING) {
  for (const vp of gating) {
    test(`UXF-001 nothing scrolls on its own on ${path} at ${vp.name}`, async ({ browser }) => {
      const page = await open(browser, path, vp.width, vp.height);
      const r = await measureOverflow(page, adapter.scrollContainersAllowed);
      expect(r.frames.length, 'the page embeds a drawing').toBeGreaterThan(0);
      expect(r.scrollContainers.filter((c) => !c.allowed).map((c) => `${c.axis} ${c.in} ${c.desc}`), 'scroll containers').toEqual([]);
      expect(r.frames.filter(frameOverflows).map((f) => `${f.src} ${f.width}x${f.height} holds ${f.docWidth}x${f.docHeight}`), 'frames that scroll or cut off').toEqual([]);
      await page.context().close();
    });
  }
}

// UXF-002: every drawing of the gallery takes the full width of the text column and its full height:
// the frame is as wide as the column, as high as its document, and the graph fits inside it.
for (const vp of gating) {
  test(`UXF-002 every drawing takes the column's width and its own height at ${vp.name}`, async ({ browser }) => {
    const page = await open(browser, GALLERY, vp.width, vp.height);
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
        const h = d.documentElement.scrollHeight;
        if (Math.abs(r.height - h) > 2) out.push(`${src}: ${Math.round(r.height)} high for a document of ${h}`);
        const svg = d.querySelector('svg.graph');
        if (svg && svg.getBoundingClientRect().right > d.documentElement.clientWidth + 1)
          out.push(`${src}: graph ends at ${Math.round(svg.getBoundingClientRect().right)} in ${d.documentElement.clientWidth}`);
      }
      return out;
    });
    expect(bad).toEqual([]);
    await page.context().close();
  });
}

// UXF-003: one spacing scale, no card in a card. The frame draws no box of its own, a drawing's cards
// line up with the text column, and inside each card the heading, the body and the table start at
// one inner padding, every padding a step of the site's own scale (the --b10x-space-* tokens).
for (const vp of gating) {
  test(`UXF-003 drawings sit on the page's spacing scale at ${vp.name}`, async ({ browser }) => {
    const page = await open(browser, GALLERY, vp.width, vp.height);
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
    await page.context().close();
  });
}

// UXF-004: a drawing follows the theme the reader chose on the site, not the system's, and shows no
// theme switch of its own.
for (const [system, chosen] of [['light', 'dark'], ['dark', 'light']] as const) {
  test(`UXF-004 a drawing follows the site's ${chosen} theme on a ${system} system`, async ({ browser }) => {
    const page = await open(browser, GALLERY, 1440, 900, system, chosen);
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
    await page.context().close();
  });
}

// UXF-005: a drawing on the gallery does not repeat the heading and summary written above it.
test('UXF-005 a drawing does not repeat the heading and summary above it', async ({ browser }) => {
  const page = await open(browser, GALLERY, 1440, 900);
  const shown = await page.evaluate(() =>
    [...document.querySelectorAll('iframe')].flatMap((f) => {
      const d = f.contentDocument!;
      return [...d.querySelectorAll('header.top h1, header.top .summary')]
        .filter((e) => (e as HTMLElement).offsetParent !== null)
        .map((e) => `${f.getAttribute('src')}: ${e.tagName.toLowerCase()}`);
    }),
  );
  expect(shown).toEqual([]);
  await page.context().close();
});

// UXF-006: the gallery links every drawing from its first screen, so a reader reaches one far down in
// one action instead of scrolling past the drawings above it.
for (const vp of gating) {
  test(`UXF-006 the first screen of the gallery links every drawing at ${vp.name}`, async ({ browser }) => {
    const page = await open(browser, GALLERY, vp.width, vp.height);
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
    await page.context().close();
  });
}

// UXF-007: no table of a docs page scrolls sideways: every table fits its column, long identifiers
// wrap inside their cells.
const TABLE_PAGES = ['/cloudspec/docs/blocks/1-contracts', '/cloudspec/docs/blocks/5-workloads', '/cloudspec/docs/blocks/11-translation', '/cloudspec/docs/cli'];
for (const path of TABLE_PAGES) {
  for (const vp of gating) {
    test(`UXF-007 no table scrolls sideways on ${path} at ${vp.name}`, async ({ browser }) => {
      const page = await open(browser, path, vp.width, vp.height);
      const r = await measureOverflow(page, adapter.scrollContainersAllowed);
      expect(r.scrollContainers.filter((c) => !c.allowed).map((c) => `${c.axis} ${c.desc} ${c.scroll} in ${c.client}`)).toEqual([]);
      expect(r.overflow).toEqual([]);
      await page.context().close();
    });
  }
}

// UXF-008: the docs sidebar stays whole in view at the bottom of a page, where the footer shows.
const SIDEBAR_PAGES = ['/cloudspec/docs/cli', '/cloudspec/docs/architectures', '/cloudspec/docs/blocks/6-platform', '/cloudspec/docs/layers/workloads'];
for (const path of SIDEBAR_PAGES) {
  for (const vp of gating) {
    test(`UXF-008 the sidebar is whole in view at the bottom of ${path} at ${vp.name}`, async ({ browser }) => {
      const page = await open(browser, path, vp.width, vp.height);
      await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
      await page.waitForTimeout(100);
      const sidebar = adapter.alwaysVisible.find((a) => a.name === 'sidebar')!;
      const [v] = await checkAlwaysVisible(page, [sidebar], path);
      expect(`${v.status} ${JSON.stringify(v.box)}`).toMatch(/^ok /);
      const footer = await page.locator('footer').first().boundingBox();
      expect(footer, 'the footer is in view at the bottom').not.toBeNull();
      await page.context().close();
    });
  }
}
