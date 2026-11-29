// Shared setup for the specs: paths, the served site, and the `test` every spec imports, whose browser
// sends no request beyond the local site.

import { resolve } from 'node:path';
import { test as playwrightTest } from '@playwright/test';
import { adapter } from '../adapter.ts';
import { loadFindings } from '../core/findings.ts';
import { loadScenarios } from '../core/scenarios.ts';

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
 * No request leaves the machine, and none reaches anything but the local site: the browser sends
 * every request to the closed proxy of the global setup (`UX_CLOSED_PROXY`, which drops each
 * connection), except one to the site's own host and port; `<-loopback>` takes away the browser's own
 * exemption of the loopback addresses. Names are resolved by the proxy, so the browser looks up no
 * name either. Set once per browser at its launch: no request passes through the test process.
 */
export const test = playwrightTest.extend<object, object>({
  launchOptions: [
    async ({ launchOptions }, use) => {
      const server = process.env.UX_CLOSED_PROXY;
      if (!server) throw new Error('UX_CLOSED_PROXY unset: the global setup did not run');
      await use({ ...launchOptions, proxy: { server, bypass: `<-loopback>,${new URL(base()).host}` } });
    },
    { scope: 'worker' },
  ],
});
