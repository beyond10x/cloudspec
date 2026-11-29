// A rehype plugin of the docs: the text of a table cell gets a break point (<wbr>) where a name has
// a part of its own, so a long identifier wraps there and never inside a word, and the table still
// fits its column (site.css lets nothing else break a word). The break points:
// - before a dot inside a name (`cloud|.workloads|.CheckKind`), so no line ends in a dot that would read as
//   the end of a sentence;
// - after a run of `_`, `/`, `:` or `-` (`binding_|unknown_|part.yaml`);
// - between a lower-case letter or digit and an upper-case letter (`ReleaseClaim|Bindings`);
// - every 8 characters of a run of 16 or more hex digits (a digest or a revision).
// A flag kept whole by src/rehype-code-flags.ts (<span class="cloudspec-flag">) gets none.

interface Node {
  type: string;
  tagName?: string;
  value?: string;
  properties?: Record<string, unknown>;
  children?: Node[];
}

/** The offsets inside `word` (no white space) after which it may break. */
export function breakPoints(word: string): number[] {
  const at = new Set<number>();
  for (const m of word.matchAll(/\.+(?=\w)/g)) at.add(m.index!);
  for (const m of word.matchAll(/[_/:-]+/g)) at.add(m.index! + m[0].length);
  for (const m of word.matchAll(/[a-z0-9](?=[A-Z])/g)) at.add(m.index! + 1);
  for (const m of word.matchAll(/[0-9a-f]{16,}/g)) for (let i = 8; i < m[0].length; i += 8) at.add(m.index! + i);
  return [...at].filter((i) => i > 0 && i < word.length).sort((a, b) => a - b);
}

/**
 * A dot that is no break point, followed by a sign (`devices.<kind>`), is joined to it with a word
 * joiner (U+2060): the browser breaks a line between a dot and `<` on its own.
 */
const join = (piece: string): string => piece.replace(/\.(?=[^\w.\s])/g, '.\u2060');

function split(text: string): Node[] {
  const out: Node[] = [];
  const wbr = (): Node => ({type: 'element', tagName: 'wbr', properties: {}, children: []});
  for (const part of text.split(/(\s+)/)) {
    if (part === '') continue;
    if (/^\s+$/.test(part)) {
      out.push({type: 'text', value: part});
      continue;
    }
    let from = 0;
    for (const at of breakPoints(part)) {
      out.push({type: 'text', value: join(part.slice(from, at))}, wbr());
      from = at;
    }
    out.push({type: 'text', value: join(part.slice(from))});
  }
  return out;
}

function walk(node: Node, inCell: boolean): void {
  if (!node.children) return;
  const cell = inCell || (node.type === 'element' && (node.tagName === 'td' || node.tagName === 'th'));
  const children: Node[] = [];
  for (const child of node.children) {
    if (child.type === 'text' && cell && child.value) children.push(...split(child.value));
    else if (Array.isArray(child.properties?.className) && child.properties.className.includes('cloudspec-flag')) children.push(child);
    else {
      walk(child, cell);
      children.push(child);
    }
  }
  node.children = children;
}

export default function rehypeTableBreaks() {
  return (tree: Node): void => walk(tree, false);
}
