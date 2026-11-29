// A client module of the site: a docs table that is wider than its column with the names in its
// cells whole gets the class cloudspec-table-names (site.css breaks those names between their
// parts); one still too wide gets cloudspec-table-tight (its words break anywhere). So every table
// fits and nothing scrolls sideways. Run after each route change and on resize. The element the
// hash names stays where it was on the screen (keep-hash.ts).

import {keepHashInView} from './keep-hash';

const NAMES = 'cloudspec-table-names';
const TIGHT = 'cloudspec-table-tight';

// In three steps, each only when the one before does not fit: names whole, then broken between their
// parts (NAMES), then every word anywhere (TIGHT).
function fitTables(): void {
  const over = (w: HTMLElement) => w.scrollWidth > w.clientWidth + 1;
  for (const wrap of document.querySelectorAll<HTMLElement>('.markdown .b10x-table-wrap')) {
    wrap.classList.remove(NAMES, TIGHT);
    if (over(wrap)) wrap.classList.add(NAMES);
    if (over(wrap)) wrap.classList.add(TIGHT);
  }
}

function fit(): void {
  keepHashInView(fitTables);
}

let pending = 0;
function later(): void {
  cancelAnimationFrame(pending);
  pending = requestAnimationFrame(fit);
}

if (typeof window !== 'undefined') {
  window.addEventListener('resize', later);
  window.addEventListener('load', fit);
}

export function onRouteDidUpdate(): void {
  fit();
}
