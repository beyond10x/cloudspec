// The cloudspec documentation site (Docusaurus, website/) as the ui-iteration-loop sees it.

import type { Adapter } from './core/types.ts';

// Docusaurus sets it when the page has hydrated.
const READY = 'html[data-has-hydrated="true"]';

export const adapter: Adapter = {
  name: 'cloudspec documentation site',
  site: {
    buildDir: '../website/build',
    basePath: '/cloudspec/',
    sitemap: 'sitemap.xml',
    home: '/cloudspec/',
  },
  viewports: {
    gating: [
      { name: '1440x900', width: 1440, height: 900 },
      { name: '1280x800', width: 1280, height: 800 },
    ],
    measured: [
      { name: '1024x768', width: 1024, height: 768 },
      { name: '768x1024', width: 768, height: 1024 },
      { name: '390x844', width: 390, height: 844 },
    ],
  },
  themes: ['light', 'dark'],
  themeAttribute: 'data-theme',
  // Docusaurus sets it when the page has hydrated; until then a sidebar category without a page of its
  // own links its first page instead of "#" (UXF-024).
  ready: READY,
  alwaysVisible: [
    { name: 'navbar', locate: { role: 'navigation', name: 'Main', css: 'nav[aria-label="Main"]' } },
    // Below 997 px the toggle sits in the collapsed navbar menu, as Docusaurus lays it out.
    { name: 'theme toggle', locate: { role: 'button', name: /dark and light mode/i, css: 'button[aria-label*="dark and light mode"]' }, minWidth: 997 },
    // The sidebar is reachable without a nested scroll, not always in view: only the page scrolls
    // (the site owner: "too many nesting scrollboxes, just remove the nesting"), so a sidebar
    // longer than the screen lies in the page and scrolls with it (UXF-011). One that fits stays
    // in view beside the page.
    { name: 'sidebar', locate: { role: 'navigation', name: 'Docs sidebar', css: 'nav[aria-label="Docs sidebar"]' }, minWidth: 997, pathPrefix: '/cloudspec/docs', reach: 'page-scroll' },
  ],
  primaryRegion: 'main',
  // Gate 1 of this site: nothing scrolls on its own but the page and code blocks. The two
  // navigation columns (the docs sidebar and the table of contents) scroll with the page (UXF-011).
  scrollContainersAllowed: 'pre, .theme-code-block, [class*="codeBlock"]',
  guidanceCue: null,
  protectedFocus: null,
  axeTags: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'],
  // The gallery holds every drawing, each drawn by the one renderer; axe checks the page without its
  // frames there, and the drawings on the landing page and Getting started, where it enters them.
  axeSkipFramesOn: ['/cloudspec/docs/architectures'],
  keyboard: {
    skipLink: /skip to (main )?content/i,
    mustReach: ['theme toggle', 'navbar'],
    maxTabs: 40,
    ready: READY,
    // The walk runs on one page of each layout: the landing page, a page of text, the gallery of
    // drawings and a generated reference page. Every docs page shares the navbar and skip link.
    pages: ['/cloudspec/', '/cloudspec/docs/getting-started', '/cloudspec/docs/architectures', '/cloudspec/docs/blocks/5-workloads'],
  },
  hubWords: ['documentation', 'docs', 'overview', 'reference', 'format', 'commands'],
  screenOnly: { maxActions: 15, maxScrolls: 8, viewport: '1440x900', theme: 'light' },
  settleMs: 250,
  keyShots: ['/cloudspec/docs/architectures', '/cloudspec/docs/layers/workloads'],
  dirs: { scenarios: 'scenarios', findings: 'findings', rounds: 'rounds', baseline: 'baseline.json' },
};
