// A flag of a command line (`-p`, `--coverage`, `--image-tag`): the browser may break a line right
// after its dash, so the docs keep each flag whole in a <span class="cloudspec-flag"> that site.css
// holds on one line. Used for inline code (rehype-code-flags.ts) and code blocks
// (theme/CodeBlock/Line/Token).

const FLAG = /((?:^|(?<=[\s[(]))--?[A-Za-z][\w-]*)/;
const WHOLE = /^--?[A-Za-z][\w-]*$/;

/** The text cut into flags and the text between them, in order; empty parts are left out. */
export function flagParts(text: string): {flag: boolean; text: string}[] {
  return text
    .split(FLAG)
    .filter((part) => part !== '')
    .map((part) => ({flag: WHOLE.test(part), text: part}));
}

/** Whether the text may hold a flag at all. */
export function mayHoldFlag(text: string): boolean {
  return /--?[A-Za-z]/.test(text);
}
