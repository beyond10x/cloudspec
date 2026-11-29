// A client module of the site: the two navigation columns of a docs page, the sidebar and the
// table of contents, never scroll on their own; only the page scrolls. A column that fits the
// screen below the navbar stays in view while the page scrolls (site.css: the sidebar fixed, the
// table of contents sticky); one that does not fit lies in the page and scrolls with it. Each
// column gets data-cloudspec-fits when it fits. Run after each route change, on resize and when
// the sidebar opens or closes a category.

const FITS = 'data-cloudspec-fits';

const mark = (el: Element | null, fits: boolean) => {
  if (!el) return;
  if (fits) el.setAttribute(FITS, '');
  else el.removeAttribute(FITS);
};

function fit(): void {
  const screen = window.innerHeight;
  const navbar = document.querySelector<HTMLElement>('.navbar')?.offsetHeight ?? 0;

  // The sidebar: the column's padding (the room under the navbar) and its other parts, plus its
  // links with the padding around them. Measured from the content, not from the column's box, which
  // is the screen high while the column is fixed.
  const column = document.querySelector<HTMLElement>('.theme-doc-sidebar-container [class*="sidebarViewport_"] > [class*="sidebar_"]');
  const nav = column?.querySelector<HTMLElement>(':scope > nav.menu');
  const links = nav?.querySelector<HTMLElement>(':scope > .menu__list');
  if (column && nav && links) {
    const pad = (el: HTMLElement) => parseFloat(getComputedStyle(el).paddingTop) + parseFloat(getComputedStyle(el).paddingBottom);
    let needed = pad(column) + pad(nav) + links.offsetHeight;
    for (const part of column.children) if (part !== nav) needed += (part as HTMLElement).offsetHeight;
    mark(document.querySelector('.theme-doc-sidebar-container'), needed <= screen + 0.5);
  }

  // The table of contents: its links below the navbar, with the gap of 1rem the theme keeps above
  // and below it.
  const toc = document.querySelector<HTMLElement>('.theme-doc-toc-desktop');
  if (toc) {
    const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
    const list = toc.firstElementChild as HTMLElement | null;
    const needed = list ? list.offsetHeight : toc.scrollHeight;
    mark(toc, needed <= screen - navbar - 2 * rem + 0.5);
  }
}

let pending = 0;
function later(): void {
  cancelAnimationFrame(pending);
  pending = requestAnimationFrame(fit);
}

let watched: Element | null = null;
const resized = typeof ResizeObserver !== 'undefined' ? new ResizeObserver(later) : null;

function watch(): void {
  const links = document.querySelector('.theme-doc-sidebar-container nav.menu > .menu__list');
  if (resized && links !== watched) {
    if (watched) resized.unobserve(watched);
    if (links) resized.observe(links);
    watched = links;
  }
  fit();
}

if (typeof window !== 'undefined') {
  window.addEventListener('resize', later);
  window.addEventListener('load', watch);
}

export function onRouteDidUpdate(): void {
  watch();
}
