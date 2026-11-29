// The element the address's hash names stays where the reader sees it while a client module changes
// the layout. Docusaurus scrolls it into view when a page opens on a hash; a table fitted
// (table-fit.ts) or a drawing sized (drawing-frames.ts) above it after that would move it off the
// screen. It is held only while it is on the screen, so a reader who scrolled away is not moved.

export function keepHashInView(change: () => void): void {
  const id = decodeURIComponent(window.location.hash.slice(1));
  const target = id ? document.getElementById(id) : null;
  const before = target?.getBoundingClientRect().top;
  change();
  if (!target || before === undefined || before < 0 || before >= window.innerHeight) return;
  const moved = target.getBoundingClientRect().top - before;
  if (Math.abs(moved) >= 1) window.scrollBy({top: moved, behavior: 'instant'});
}
