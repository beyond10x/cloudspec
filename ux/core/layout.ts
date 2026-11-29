// The layout contract's measurements: overflow, scroll containers (in the page and in its frames),
// frames sized to their content, always-visible elements, keyboard reach, layout shift.

import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import type { Locator, Page } from '@playwright/test';
import type { ImpactValue, NodeResult } from 'axe-core';
import type { AlwaysVisible, Locate } from './types.ts';

export interface OverflowItem {
  desc: string;
  right: number;
  limit: number;
  against: 'parent' | 'viewport';
}

/** An element that scrolls on its own: overflow auto or scroll on an axis, and more content than room on it. */
export interface ScrollContainer {
  desc: string;
  axis: 'x' | 'y';
  scroll: number;
  client: number;
  /** `page`, or the path of the frame the element is in. */
  in: string;
  allowed: boolean;
}

/** An iframe of the page: its box and the size of the document inside it. */
export interface FrameBox {
  src: string;
  width: number;
  height: number;
  docWidth: number;
  docHeight: number;
  /** The height of what the document holds: its body with its margins (0 when not loaded). */
  contentHeight: number;
  border: number;
  padding: number;
  loaded: boolean;
}

export interface OverflowResult {
  docScroll: number;
  overflow: OverflowItem[];
  scrollContainers: ScrollContainer[];
  frames: FrameBox[];
  clipped: string[];
}

/**
 * Runs in the page. Plain function, no helpers from outside: Playwright serialises it.
 *
 * Checks what is drawn, not layout boxes: every text run and every replaced or wide element (img, svg,
 * video, canvas, iframe, form controls, table, pre) must end inside its block container and inside the
 * viewport. Content inside a scroll container is measured as a scroll container, content inside an
 * overflow-hidden box as clipped, content in a fixed layer (skip links, off-canvas menus) is left to
 * the always-visible check. One failure per block container.
 *
 * Scroll containers are found on both axes, in the page and in every same-origin frame; `allowed`
 * marks the ones the adapter permits (code blocks, say). Each iframe reports the
 * size of its document beside its own box: a document larger than its frame scrolls or is cut off.
 */
function overflowInPage(allowed: string): OverflowResult {
  const vw = document.documentElement.clientWidth;
  const se = document.scrollingElement ?? document.documentElement;
  const docScroll = Math.max(0, se.scrollWidth - vw);
  const cache = new Map<Element, CSSStyleDeclaration>();
  const st = (e: Element): CSSStyleDeclaration => {
    let s = cache.get(e);
    if (!s) {
      s = (e.ownerDocument.defaultView ?? window).getComputedStyle(e);
      cache.set(e, s);
    }
    return s;
  };
  const desc = (el: Element): string => {
    let s = el.tagName.toLowerCase();
    if (el.id) s += '#' + el.id;
    const cls = [...el.classList].filter((c) => !/_[A-Za-z0-9-]{4}$/.test(c)).slice(0, 2);
    if (cls.length) s += '.' + cls.join('.');
    const t = (el.textContent ?? '').replace(/\s+/g, ' ').trim().slice(0, 40);
    return t ? `${s} "${t}"` : s;
  };
  const overflow: OverflowItem[] = [];
  const scrollContainers: ScrollContainer[] = [];
  const frames: FrameBox[] = [];
  const clipped: string[] = [];
  const scrolls = (v: string) => v === 'auto' || v === 'scroll';
  const scan = (doc: Document, where: string) => {
    for (const el of doc.body ? doc.body.querySelectorAll('*') : []) {
      const cs = st(el);
      // Not shown: no box the reader can scroll (a closed menu drawer is visibility: hidden).
      if (cs.display === 'none' || cs.visibility === 'hidden' || el.clientWidth === 0 || el.clientHeight === 0) continue;
      if (scrolls(cs.overflowX) && el.scrollWidth > el.clientWidth + 1)
        scrollContainers.push({ desc: desc(el), axis: 'x', scroll: el.scrollWidth, client: el.clientWidth, in: where, allowed: el.matches(allowed) });
      if (scrolls(cs.overflowY) && el.scrollHeight > el.clientHeight + 1)
        scrollContainers.push({ desc: desc(el), axis: 'y', scroll: el.scrollHeight, client: el.clientHeight, in: where, allowed: el.matches(allowed) });
    }
  };
  scan(document, 'page');
  for (const f of document.querySelectorAll('iframe')) {
    const cs = st(f);
    if (cs.display === 'none') continue;
    const r = f.getBoundingClientRect();
    let doc: Document | null = null;
    try {
      doc = f.contentDocument;
    } catch {
      doc = null;
    }
    const loaded = !!doc && doc.readyState === 'complete' && doc.location.href !== 'about:blank';
    const de = loaded ? doc!.documentElement : null;
    frames.push({
      src: f.getAttribute('src') ?? '',
      // The box the document is shown in: inside the border and the padding.
      width: f.clientWidth - Math.round(parseFloat(cs.paddingLeft) + parseFloat(cs.paddingRight)),
      height: f.clientHeight - Math.round(parseFloat(cs.paddingTop) + parseFloat(cs.paddingBottom)),
      docWidth: de ? de.scrollWidth : 0,
      docHeight: de ? de.scrollHeight : 0,
      contentHeight: de && doc!.body ? Math.ceil(doc!.body.getBoundingClientRect().height + parseFloat(st(doc!.body).marginTop) + parseFloat(st(doc!.body).marginBottom)) : 0,
      border: Math.round(parseFloat(cs.borderTopWidth) + parseFloat(cs.borderLeftWidth)),
      padding: Math.round(parseFloat(cs.paddingTop) + parseFloat(cs.paddingLeft)),
      loaded,
    });
    if (loaded) scan(doc!, f.getAttribute('src') ?? 'iframe');
  }
  const context = (e: Element): { kind: 'fixed' | 'scroll' | 'clip' | null; at?: Element } => {
    for (let a: Element | null = e; a && a !== document.body && a !== document.documentElement; a = a.parentElement) {
      const s = st(a);
      if (s.position === 'fixed') return { kind: 'fixed' };
      if (scrolls(s.overflowX)) return { kind: 'scroll' };
      if (s.overflowX === 'hidden' || s.overflowX === 'clip') return { kind: 'clip', at: a };
    }
    return { kind: null };
  };
  const blockOf = (e: Element): Element => {
    for (let a: Element | null = e; a && a !== document.body; a = a.parentElement) {
      const d = st(a).display;
      if (!d.startsWith('inline') && d !== 'contents') return a;
    }
    return document.body;
  };
  const failed = new Set<Element>();
  const check = (owner: Element, rect: DOMRect, from: Element) => {
    if (rect.width < 1 || rect.height < 1) return;
    const c = context(from);
    if (c.kind === 'fixed' || c.kind === 'scroll') return;
    if (c.kind === 'clip') {
      const cr = c.at!.getBoundingClientRect();
      if (cr.width > 1 && rect.right > cr.right + 1) clipped.push(desc(owner));
      return;
    }
    const block = blockOf(from);
    const br = block.getBoundingClientRect();
    let against: OverflowItem['against'];
    let limit: number;
    if (rect.right > vw + 1) {
      against = 'viewport';
      limit = vw;
    } else if (rect.right > br.right + 1) {
      against = 'parent';
      limit = br.right;
    } else return;
    if (failed.has(block)) return;
    failed.add(block);
    overflow.push({ desc: desc(block), right: Math.round(rect.right), limit: Math.round(limit), against });
  };
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  const range = document.createRange();
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    const p = n.parentElement;
    if (!p || !(n.textContent ?? '').trim() || st(p).visibility === 'hidden') continue;
    if (p.closest('svg, script, style, noscript, template')) continue;
    range.selectNodeContents(n);
    check(p, range.getBoundingClientRect(), p);
  }
  for (const el of document.body.querySelectorAll('img, svg, video, canvas, iframe, input, select, textarea, table, pre')) {
    if (el.parentElement?.closest('svg')) continue;
    if (st(el).visibility === 'hidden') continue;
    check(el, el.getBoundingClientRect(), el.parentElement ?? el);
  }
  return { docScroll, overflow, scrollContainers, frames, clipped: [...new Set(clipped)] };
}

export async function measureOverflow(page: Page, allowed: string): Promise<OverflowResult> {
  return page.evaluate(overflowInPage, allowed);
}

/** A frame whose document is larger than its box (it scrolls inside the page, or cuts its content off), or a box taller than what its document holds (empty space under it). */
export function frameOverflows(f: FrameBox): boolean {
  return !f.loaded || f.docHeight > f.height || f.docWidth > f.width || f.height > f.contentHeight + 1;
}

/**
 * Load every iframe of the page, lazy ones included (made eager), wait until every document is
 * complete and every frame's height has held still for three reads, then go back to the top. A
 * frame that sizes itself to its content (it posts its height) has done so when this returns.
 */
export async function loadFrames(page: Page, settleMs = 150, maxMs = 10_000): Promise<void> {
  const frames = page.locator('iframe');
  const n = await frames.count();
  if (n === 0) return;
  // A lazy frame far down loads once the reader comes near it; here every frame loads now.
  await page.evaluate(() => document.querySelectorAll('iframe[loading="lazy"]').forEach((f) => f.setAttribute('loading', 'eager')));
  const heights = () =>
    page.evaluate(() =>
      [...document.querySelectorAll('iframe')].map((e) => {
        if (getComputedStyle(e).display === 'none') return 0;
        try {
          const d = e.contentDocument;
          if (!d || d.readyState !== 'complete' || d.location.href === 'about:blank') return -1;
        } catch {
          return 0;
        }
        return Math.round(e.getBoundingClientRect().height);
      }),
    );
  const end = Date.now() + maxMs;
  let last = '';
  let same = 0;
  let nudged = false;
  while (Date.now() < end && same < 3) {
    await page.waitForTimeout(settleMs);
    const h = await heights();
    const key = h.join(',');
    same = !h.includes(-1) && key === last ? same + 1 : 0;
    last = key;
    // A browser that keeps a lazy frame waiting: bring each one that has not loaded into view.
    if (!nudged && Date.now() > end - maxMs / 2 && h.includes(-1)) {
      nudged = true;
      for (let i = 0; i < h.length; i++) if (h[i] === -1) await frames.nth(i).scrollIntoViewIfNeeded();
    }
  }
  await page.evaluate(() => window.scrollTo(0, 0));
}

export async function locate(page: Page, l: Locate): Promise<Locator | null> {
  const opts = l.name === undefined ? {} : { name: l.name, exact: typeof l.name === 'string' };
  const root = l.scope ? page.locator(l.scope).first() : page;
  // A CSS selector, when the adapter gives one, is tried first: a role query walks the whole
  // accessibility tree, which on a long reference page costs a second per element.
  const candidates = l.css ? [root.locator(l.css), root.getByRole(l.role, opts)] : [root.getByRole(l.role, opts)];
  for (const loc of candidates) {
    const n = await loc.count();
    for (let i = 0; i < n; i++) if (await loc.nth(i).isVisible()) return loc.nth(i);
  }
  return null;
}

export type VisibleStatus = 'ok' | 'missing' | 'clipped' | 'covered' | 'nested-scroll' | 'pinned-cut' | 'n/a';

export interface VisibleResult {
  name: string;
  status: VisibleStatus;
  box?: { x: number; y: number; width: number; height: number };
}

export function appliesTo(a: AlwaysVisible, path: string, width: number): boolean {
  if (a.minWidth !== undefined && width < a.minWidth) return false;
  if (a.pathPrefix !== undefined && !path.startsWith(a.pathPrefix)) return false;
  return true;
}

/**
 * Runs in the page: for each CSS selector (inside the first match of its scope), the index of the
 * first match that is visible as Playwright's `isVisible` reads it (a box larger than nothing, not
 * hidden by `checkVisibility` or `visibility`, `display: contents` visible through a child), or -1.
 * Plain function: Playwright serialises it.
 */
function firstVisibleInPage(specs: { css: string; scope?: string }[]): number[] {
  const visible = (e: Element): boolean => {
    const cs = getComputedStyle(e);
    if (cs.display === 'contents') {
      for (const c of e.childNodes) {
        if (c.nodeType === Node.ELEMENT_NODE && visible(c as Element)) return true;
        if (c.nodeType === Node.TEXT_NODE) {
          const range = document.createRange();
          range.selectNodeContents(c);
          const r = range.getBoundingClientRect();
          if (r.width > 0 && r.height > 0) return true;
        }
      }
      return false;
    }
    if (!e.checkVisibility() || cs.visibility !== 'visible') return false;
    const r = e.getBoundingClientRect();
    return r.width > 0 && r.height > 0;
  };
  return specs.map(({ css, scope }) => {
    const root = scope ? document.querySelector(scope) : document;
    if (!root) return -1;
    const all = [...root.querySelectorAll(css)];
    return all.findIndex(visible);
  });
}

/**
 * Runs in the page, on the element found for an always-visible item: its box and its status. Plain
 * function: Playwright serialises it. Reach `in-view`: `clipped` when the box is not whole on the
 * screen, `covered` when another element is on top at its centre. Reach `page-scroll`:
 * `nested-scroll` when the element, a box it lies in or a box it holds scrolls on its own;
 * `pinned-cut` when it lies in a fixed or sticky box whose content does not fit the screen below that
 * box's top offset, so part of it is reached by no scroll.
 */
function visibleStatusInPage(e: Element, arg: { reach: 'in-view' | 'page-scroll'; width: number; height: number }): { status: VisibleStatus; box: { x: number; y: number; width: number; height: number } } {
  const r = e.getBoundingClientRect();
  const box = { x: r.x, y: r.y, width: r.width, height: r.height };
  if (arg.reach === 'page-scroll') {
    const scrolls = (v: string) => v === 'auto' || v === 'scroll';
    const around: Element[] = [];
    for (let a: Element | null = e; a && a !== document.body && a !== document.documentElement; a = a.parentElement) around.push(a);
    for (const el of [...around, ...e.querySelectorAll('*')]) {
      const cs = getComputedStyle(el);
      if (cs.display === 'none' || cs.visibility === 'hidden') continue;
      if ((scrolls(cs.overflowY) && el.scrollHeight > el.clientHeight + 1) || (scrolls(cs.overflowX) && el.scrollWidth > el.clientWidth + 1)) return { status: 'nested-scroll', box };
    }
    for (const a of around) {
      const cs = getComputedStyle(a);
      if (cs.position !== 'fixed' && cs.position !== 'sticky') continue;
      const top = cs.position === 'fixed' ? a.getBoundingClientRect().top : parseFloat(cs.top) || 0;
      if (Math.max(a.getBoundingClientRect().height, a.scrollHeight) > innerHeight - Math.max(0, top) + 0.5) return { status: 'pinned-cut', box };
    }
    return { status: 'ok', box };
  }
  if (box.x < -0.5 || box.y < -0.5 || box.x + box.width > arg.width + 0.5 || box.y + box.height > arg.height + 0.5) return { status: 'clipped', box };
  const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
  return { status: !!hit && (hit === e || e.contains(hit)) ? 'ok' : 'covered', box };
}

/**
 * The always-visible items at the page's current size and scroll. Each item's element is the first
 * visible match of its CSS selector, all found in one call into the page; an item without a CSS
 * selector, or with no visible match of it, is located as `locate` does (the selector, then the role).
 */
export async function checkAlwaysVisible(page: Page, items: AlwaysVisible[], path: string): Promise<VisibleResult[]> {
  const vp = page.viewportSize() ?? { width: 0, height: 0 };
  const applies = items.filter((a) => appliesTo(a, path, vp.width));
  const withCss = applies.filter((a) => a.locate.css);
  const found = await page.evaluate(firstVisibleInPage, withCss.map((a) => ({ css: a.locate.css!, scope: a.locate.scope })));
  const out: VisibleResult[] = [];
  for (const a of items) {
    if (!applies.includes(a)) {
      out.push({ name: a.name, status: 'n/a' });
      continue;
    }
    const i = withCss.indexOf(a);
    const loc =
      i >= 0 && found[i] >= 0
        ? (a.locate.scope ? page.locator(a.locate.scope).first() : page).locator(a.locate.css!).nth(found[i])
        : await locate(page, a.locate);
    if (!loc) {
      out.push({ name: a.name, status: 'missing' });
      continue;
    }
    const { status, box } = await loc.evaluate(visibleStatusInPage, { reach: a.reach ?? 'in-view', width: vp.width, height: vp.height });
    out.push({ name: a.name, status, box });
  }
  return out;
}

export interface KeyboardResult {
  skipLinkFirst: boolean;
  skipMovesFocus: boolean;
  reached: Record<string, boolean>;
}


export async function keyboardWalk(
  page: Page,
  url: string,
  skipLink: RegExp,
  targets: { name: string; locate: Locate }[],
  maxTabs: number,
  ready?: string,
): Promise<KeyboardResult> {
  const open = async () => {
    await page.goto(url);
    if (ready) await page.locator(ready).first().waitFor({ state: 'attached' });
  };
  // A page already open at `url` with nothing focused (loaded and only read since) starts the first
  // walk as it stands; any other page is loaded first.
  const asLoaded = page.url() === url && (await page.evaluate(() => !document.activeElement || document.activeElement === document.body));
  if (asLoaded && ready) await page.locator(ready).first().waitFor({ state: 'attached' });
  if (!asLoaded) await open();
  await page.keyboard.press('Tab');
  const first = await page.evaluate(() => {
    const a = document.activeElement as HTMLElement | null;
    return a ? (a.getAttribute('aria-label') ?? a.innerText ?? '').trim() : '';
  });
  const skipLinkFirst = skipLink.test(first);
  let skipMovesFocus = false;
  if (skipLinkFirst) {
    const target = await page.evaluate(() => (document.activeElement as HTMLAnchorElement | null)?.getAttribute('href') ?? '');
    await page.keyboard.press('Enter');
    await page.waitForTimeout(100);
    // Focus is on the skip link's target or inside it.
    const past = () =>
      page.evaluate((href) => {
        const t = href.startsWith('#') ? document.getElementById(href.slice(1)) : null;
        const a = document.activeElement;
        return !!t && !!a && a !== document.body && (t === a || t.contains(a));
      }, target);
    skipMovesFocus = await past();
    if (!skipMovesFocus) {
      await page.keyboard.press('Tab');
      skipMovesFocus = await past();
    }
  }
  await open();
  const locs = new Map<string, Locator | null>();
  for (const t of targets) locs.set(t.name, await locate(page, t.locate));
  const reached: Record<string, boolean> = Object.fromEntries(targets.map((t) => [t.name, false]));
  for (let i = 0; i < maxTabs && Object.values(reached).some((v) => !v); i++) {
    await page.keyboard.press('Tab');
    for (const t of targets) {
      const loc = locs.get(t.name);
      if (reached[t.name] || !loc) continue;
      reached[t.name] = await loc.evaluate((e) => !!document.activeElement && (e === document.activeElement || e.contains(document.activeElement)));
    }
  }
  return { skipLinkFirst, skipMovesFocus, reached };
}

export const CLS_INIT = `
window.__uxShifts = [];
try {
  new PerformanceObserver((l) => { for (const e of l.getEntries()) if (!e.hadRecentInput) window.__uxShifts.push([e.startTime, e.value]); })
    .observe({ type: 'layout-shift', buffered: true });
} catch (e) { window.__uxShifts = null; }
`;

/** The time after which a shift counts as one the reader sees while reading: load done and every font in. */
export async function readyTime(page: Page): Promise<number> {
  return page.evaluate(async () => {
    await document.fonts.ready;
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    return performance.now();
  });
}

/**
 * Layout shift: `load` sums every shift since navigation (it depends on how fast fonts arrive, so it
 * varies with machine load and is reported, not ratcheted); `afterReady` sums the shifts after
 * `readyTime`, which a static page keeps at 0 on any machine.
 */
export async function readShift(page: Page, since: number): Promise<{ load: number; afterReady: number }> {
  return page.evaluate((t) => {
    const s = (window as unknown as { __uxShifts: [number, number][] | null }).__uxShifts;
    if (!s) return { load: -1, afterReady: -1 };
    const r = (x: number) => Math.round(x * 10000) / 10000;
    return { load: r(s.reduce((a, [, v]) => a + v, 0)), afterReady: r(s.filter(([at]) => at > t).reduce((a, [, v]) => a + v, 0)) };
  }, since);
}

/** One violation of an axe run: the rule, its impact, and the nodes it found (a node in a frame is
 * targeted through the frame: `['iframe', 'img']`). */
export interface AxeViolation {
  id: string;
  impact: ImpactValue | null;
  help: string;
  nodes: { target: NodeResult['target'] }[];
}

const AXE_SOURCE = readFileSync(createRequire(import.meta.url).resolve('axe-core/axe.min.js'), 'utf8');

/**
 * axe on the page as it stands, violations only, of the rules of `tags` or only of `rules`. axe checks
 * every same-origin frame of the page too (it is put into each frame, and the run in the page asks
 * them), unless `excludeFrames`, which checks the page without its frames. One run in the page and
 * no blank page to merge partial results in: a run costs one injection per frame and the rules.
 */
export async function runAxe(page: Page, only: { tags: string[] } | { rules: string[] }, opts: { excludeFrames?: boolean } = {}): Promise<AxeViolation[]> {
  const excludeFrames = !!opts.excludeFrames;
  for (const f of excludeFrames ? [page.mainFrame()] : page.frames()) await f.evaluate(`${AXE_SOURCE}\n;axe.configure({ allowedOrigins: ['<same_origin>'] });`);
  return page.evaluate(
    async ({ only, excludeFrames }) => {
      type Run = (context: unknown, options: unknown) => Promise<{ violations: AxeViolation[] }>;
      const run = (window as unknown as { axe: { run: Run } }).axe.run;
      const runOnly = 'tags' in only ? { type: 'tag', values: only.tags } : { type: 'rule', values: only.rules };
      const r = await run(excludeFrames ? { exclude: [['iframe']] } : document, { runOnly, resultTypes: ['violations'], iframes: !excludeFrames, frameWaitTime: 20_000 });
      return r.violations.map((v) => ({ id: v.id, impact: v.impact ?? null, help: v.help, nodes: v.nodes.map((n) => ({ target: n.target })) }));
    },
    { only, excludeFrames },
  );
}
