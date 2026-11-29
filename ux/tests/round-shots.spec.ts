// Round mode only: a contact sheet per page, every gating viewport in every theme, each frame taken
// settleMs after load, with every drawing frame loaded and sized.

import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { adapter } from '../adapter.ts';
import { loadFrames } from '../core/layout.ts';
import { SCENARIOS, base, test } from './env.ts';

const dir = process.env.UX_ROUND_DIR;

for (const sc of SCENARIOS.filter((s) => s.page)) {
  test(`sheet ${sc.name}`, async ({ browser }) => {
    test.skip(!dir, 'UX_ROUND_DIR unset');
    const frames: { label: string; data: string; w: number; h: number }[] = [];
    for (const vp of adapter.viewports.gating) {
      for (const theme of adapter.themes) {
        const context = await browser.newContext({ viewport: { width: vp.width, height: vp.height }, colorScheme: theme as 'light' | 'dark', reducedMotion: 'reduce' });
        const page = await context.newPage();
        await page.goto(base() + sc.page!.path, { waitUntil: 'load' });
        await page.locator(adapter.ready).waitFor({ state: 'attached' });
        await page.waitForTimeout(adapter.settleMs);
        await loadFrames(page);
        const buf = await page.screenshot({ type: 'jpeg', quality: 80 });
        frames.push({ label: `${vp.name} ${theme}`, data: buf.toString('base64'), w: vp.width, h: vp.height });
        await context.close();
      }
    }
    const context = await browser.newContext({ viewport: { width: 1400, height: 900 } });
    const page = await context.newPage();
    const cells = frames
      .map((f) => `<figure><img src="data:image/jpeg;base64,${f.data}" width="${f.w / 2}" height="${f.h / 2}"><figcaption>${f.label}</figcaption></figure>`)
      .join('');
    await page.setContent(
      `<html><body style="margin:0;padding:8px;background:#888;font:14px sans-serif">` +
        `<div style="color:#fff;margin:0 0 6px">${sc.page!.path}</div>` +
        `<div style="display:grid;grid-template-columns:repeat(2,max-content);gap:8px">${cells}</div>` +
        `<style>figure{margin:0;background:#fff}figcaption{padding:2px 4px}img{display:block}</style></body></html>`,
    );
    const shots = join(dir!, 'shots');
    mkdirSync(shots, { recursive: true });
    await page.screenshot({ path: join(shots, `sheet-${sc.name}.jpg`), type: 'jpeg', quality: 70, fullPage: true });
    await context.close();
  });
}

// Key shots: each key page at the first gating viewport in every theme, its first screen and the
// screen that starts at its first embedded drawing (or its second screen), every frame loaded.
for (const path of adapter.keyShots) {
  for (const theme of adapter.themes) {
    test(`key shot ${path} ${theme}`, async ({ browser }) => {
      test.skip(!dir, 'UX_ROUND_DIR unset');
      const vp = adapter.viewports.gating[0];
      const context = await browser.newContext({ viewport: { width: vp.width, height: vp.height }, colorScheme: theme as 'light' | 'dark', reducedMotion: 'reduce' });
      const page = await context.newPage();
      await page.goto(base() + path, { waitUntil: 'load' });
      await page.locator(adapter.ready).waitFor({ state: 'attached' });
      await page.waitForTimeout(adapter.settleMs);
      await loadFrames(page);
      const shots = join(dir!, 'shots');
      mkdirSync(shots, { recursive: true });
      const slug = path.replace(/^\/cloudspec\/?/, '').replace(/[^a-z0-9]+/gi, '-').replace(/-+$/, '') || 'home';
      await page.screenshot({ path: join(shots, `key-${slug}-${vp.name}-${theme}-1.png`) });
      await page.evaluate(() => {
        const f = document.querySelector('iframe');
        const h = f?.previousElementSibling?.previousElementSibling ?? f;
        if (h) window.scrollTo(0, h.getBoundingClientRect().top + window.scrollY - 70);
        else window.scrollTo(0, window.innerHeight - 70);
      });
      await page.waitForTimeout(300);
      await page.screenshot({ path: join(shots, `key-${slug}-${vp.name}-${theme}-2.png`) });
      await context.close();
    });
  }
}
