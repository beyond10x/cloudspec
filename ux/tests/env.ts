// Shared setup for the specs: paths, the served site, and the `test` every spec imports, whose browser
// sends no request beyond the local site.

import { resolve } from 'node:path';
import { test as playwrightTest, type Browser, type Page } from '@playwright/test';
import { adapter } from '../adapter.ts';
import { loadFindings } from '../core/findings.ts';
import { CLS_INIT } from '../core/layout.ts';
import { loadScenarios } from '../core/scenarios.ts';
import { NETWORK_INIT } from '../core/work.ts';

export { expect } from '@playwright/test';

export const UX = resolve(import.meta.dirname, '..');
export const REPO = resolve(UX, '..');
export const OUT = resolve(UX, process.env.UX_OUT ?? '.out/check');
export const ROUND_MODE = process.env.UX_MODE === 'round';
export const SITE_ROOT = resolve(UX, adapter.site.buildDir);
export const SCENARIOS = loadScenarios(resolve(UX, adapter.dirs.scenarios));
export const FINDINGS = loadFindings(resolve(UX, adapter.dirs.findings));

export function base(): string {
  const b = process.env.UX_BASE_URL;
  if (!b) throw new Error('UX_BASE_URL unset: the global setup did not run');
  return b;
}

/**
 * One page per system theme in a worker, kept from test to test: each test loads its address anew
 * in it, so a test pays for a page load and not for a browser context and a renderer of its own.
 * The context emulates the theme and reduced motion, records layout shifts (CLS_INIT) and keeps every
 * resource in the browser's timeline for the work count (NETWORK_INIT); nothing
 * the site keeps in storage is written by a test that only reads and tabs (the site writes its
 * theme only when the reader picks one). A test that sets a theme through the address, slows the
 * CPU or clicks through the site opens a context of its own.
 */
export class Tabs {
  private readonly pages = new Map<string, Page>();
  private readonly browser: Browser;

  constructor(browser: Browser) {
    this.browser = browser;
  }

  /** The page of `theme`, set to `size`, for the test to load its address in. */
  async at(theme: string, size: { width: number; height: number }): Promise<Page> {
    let page = this.pages.get(theme);
    if (!page || page.isClosed()) {
      const context = await this.browser.newContext({ viewport: size, colorScheme: theme as 'light' | 'dark', reducedMotion: 'reduce' });
      await context.addInitScript(CLS_INIT);
      await context.addInitScript(NETWORK_INIT);
      page = await context.newPage();
      this.pages.set(theme, page);
      return page;
    }
    const now = page.viewportSize();
    if (now?.width !== size.width || now?.height !== size.height) {
      // The last test's document is left before the size changes, so it is not laid out again.
      await page.goto('about:blank');
      await page.setViewportSize(size);
    }
    return page;
  }

  /** Whether `page` is one of these, which a test leaves open. */
  has(page: Page): boolean {
    return [...this.pages.values()].includes(page);
  }

  async close(): Promise<void> {
    for (const page of this.pages.values()) await page.context().close();
    this.pages.clear();
  }
}

/**
 * No request leaves the machine, and none reaches anything but the local site: the browser sends
 * every request to the closed proxy of the global setup (`UX_CLOSED_PROXY`, which drops each
 * connection), except one to the site's own host and port; `<-loopback>` takes away the browser's own
 * exemption of the loopback addresses. Names are resolved by the proxy, so the browser looks up no
 * name either. Set once per browser at its launch: no request passes through the test process.
 */
export const test = playwrightTest.extend<object, { tabs: Tabs }>({
  tabs: [
    async ({ browser }, use) => {
      const tabs = new Tabs(browser);
      await use(tabs);
      await tabs.close();
    },
    { scope: 'worker' },
  ],
  launchOptions: [
    async ({ launchOptions }, use) => {
      const server = process.env.UX_CLOSED_PROXY;
      if (!server) throw new Error('UX_CLOSED_PROXY unset: the global setup did not run');
      await use({ ...launchOptions, proxy: { server, bypass: `<-loopback>,${new URL(base()).host}` } });
    },
    { scope: 'worker' },
  ],
});
