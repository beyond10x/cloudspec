// Sizes each embedded drawing to its page. A drawing of `cloudspec render html --embeddable`
// posts its height ('cloudspec-drawing-height') once it is laid out and whenever it changes; the
// frame that holds it takes that height, so the drawing shows whole and only the page scrolls. A
// drawing that loaded before this module ran is asked for its height again
// ('cloudspec-drawing-ask'), on start and after each route change. The element the hash names
// stays where it was on the screen while a frame above it takes its height (keep-hash.ts).

import {keepHashInView} from './keep-hash';

const MESSAGE = 'cloudspec-drawing-height';
const ASK = 'cloudspec-drawing-ask';

function onMessage(event: MessageEvent): void {
  if (event.origin !== window.location.origin) return;
  const data = event.data as {type?: unknown; height?: unknown} | null;
  if (!data || data.type !== MESSAGE || typeof data.height !== 'number' || !(data.height > 0)) return;
  for (const frame of document.querySelectorAll('iframe')) {
    if (frame.contentWindow !== event.source) continue;
    const height = `${Math.ceil(data.height)}px`;
    if (frame.style.height === height) continue;
    keepHashInView(() => {
      frame.style.height = height;
    });
  }
}

function ask(): void {
  for (const frame of document.querySelectorAll('iframe')) {
    frame.contentWindow?.postMessage({type: ASK}, window.location.origin);
  }
}

if (typeof window !== 'undefined') {
  window.addEventListener('message', onMessage);
  ask();
}

export function onRouteDidUpdate(): void {
  ask();
}
