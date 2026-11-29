// A client module of the site: a docs table that is wider than its column even when every name
// breaks only between its parts gets the class cloudspec-table-tight, and site.css then lets its
// words break anywhere, so the table fits and nothing scrolls sideways. Run after each route change
// and on resize.

const TIGHT = 'cloudspec-table-tight';

function fit(): void {
  for (const wrap of document.querySelectorAll<HTMLElement>('.markdown .b10x-table-wrap')) {
    wrap.classList.remove(TIGHT);
    if (wrap.scrollWidth > wrap.clientWidth + 1) wrap.classList.add(TIGHT);
  }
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
