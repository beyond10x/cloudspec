// The generic core's view of a project. The core never imports the adapter; callers pass it in.

export interface Viewport {
  name: string;
  width: number;
  height: number;
}

export type Role = 'link' | 'button' | 'navigation' | 'searchbox' | 'combobox' | 'complementary';

export interface Locate {
  role: Role;
  name?: string | RegExp;
  css?: string;
  scope?: string;
}

export interface AlwaysVisible {
  name: string;
  locate: Locate;
  minWidth?: number;
  pathPrefix?: string;
  /**
   * `in-view` (the default): the element lies whole on the screen and nothing covers it.
   * `page-scroll`: the element may lie partly or wholly off the screen, as long as the page's own
   * scroll reaches it: nothing it lies in or holds scrolls on its own, and when it is pinned to the
   * screen (fixed or sticky) it fits there.
   */
  reach?: 'in-view' | 'page-scroll';
}

export interface Adapter {
  name: string;
  site: {
    buildDir: string;
    basePath: string;
    sitemap: string;
    home: string;
  };
  viewports: { gating: Viewport[]; measured: Viewport[] };
  themes: string[];
  themeAttribute: string;
  /** A selector that exists once the page has hydrated. A check that reads a page it loaded waits for
   * it first, so it reads the page as a reader uses it, on a fast machine or a loaded one. */
  ready: string;
  alwaysVisible: AlwaysVisible[];
  primaryRegion: string;
  scrollContainersAllowed: string;
  guidanceCue: null;
  protectedFocus: null;
  axeTags: string[];
  /** Pages where axe leaves the iframes out. */
  axeSkipFramesOn: string[];
  keyboard: {
    skipLink: RegExp;
    mustReach: string[];
    maxTabs: number;
    /** A selector that exists once the page has hydrated; the walk starts after it, as a reader's
     * first key press comes after the page is up. */
    ready?: string;
    /** The pages the walk runs on. */
    pages: string[];
  };
  hubWords: string[];
  screenOnly: { maxActions: number; maxScrolls: number; viewport: string; theme: string };
  settleMs: number;
  /** Pages the round shoots at the first gating viewport in every theme: the first screen and the screen at the first frame. */
  keyShots: string[];
  dirs: { scenarios: string; findings: string; rounds: string; baseline: string };
}

export interface Cue {
  word: string;
  weight: number;
}

export interface PageScenario {
  kind: 'page';
  path: string;
}

export interface TaskCard {
  kind: 'task';
  goal: string;
  persona: string;
  card: 'anchor' | 'rotating';
  start: string;
  cues: Cue[];
  search?: string;
}

export interface TaskTruth {
  path: string;
  hashes: string[];
  /** A text the reader must see: some element in main that holds it lies inside the viewport. */
  text?: string;
}

export interface Expectations {
  reach: boolean;
}

export interface Scenario {
  name: string;
  page?: PageScenario;
  task?: { card: TaskCard; truth: TaskTruth; expectations: Expectations };
}
