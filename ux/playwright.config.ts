import { defineConfig } from '@playwright/test';
import { specPattern } from './core/specs.ts';
import { globalTimeoutMs } from './core/work.ts';

const round = process.env.UX_MODE === 'round';

export default defineConfig({
  testDir: './tests',
  testMatch: specPattern(round ? 'round' : 'check'),
  globalSetup: './tests/global-setup.ts',
  fullyParallel: true,
  workers: process.env.UX_WORKERS ? Number(process.env.UX_WORKERS) : 4,
  retries: 0,
  timeout: 60_000,
  // A test over 60 s is killed and fails (the hang guard of a test). The check run fails past 120 s in
  // CI (CI=true); elsewhere the work count bounds it, and the run ends at the hang guard (UX_HANG_S,
  // 480 s, test-step.sh). A round (operator, not a gate) has 25 minutes.
  globalTimeout: round ? 25 * 60_000 : globalTimeoutMs(process.env),
  reporter: [['list'], ['json', { outputFile: (process.env.UX_OUT ?? '.out/check') + '/playwright.json' }]],
  outputDir: (process.env.UX_OUT ?? '.out/check') + '/test-results',
  use: {
    browserName: 'chromium',
    headless: true,
    reducedMotion: 'reduce',
    serviceWorkers: 'block',
  },
});
