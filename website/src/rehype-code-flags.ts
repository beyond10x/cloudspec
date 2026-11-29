// A rehype plugin of the docs: in inline code, a flag (`-p`, `--coverage`, `--image-tag`) is put in a
// <span class="cloudspec-flag"> that site.css keeps on one line, so a command wraps at its spaces and
// never right after a dash (src/code-flags.ts). Code blocks are highlighted in the browser; their
// flags are kept whole by theme/CodeBlock/Line/Token.

import {flagParts, mayHoldFlag} from './code-flags';

interface Node {
  type: string;
  tagName?: string;
  value?: string;
  properties?: Record<string, unknown>;
  children?: Node[];
}

function split(text: string): Node[] {
  return flagParts(text).map((part) =>
    part.flag
      ? {type: 'element', tagName: 'span', properties: {className: ['cloudspec-flag']}, children: [{type: 'text', value: part.text}]}
      : {type: 'text', value: part.text},
  );
}

function walk(node: Node, inPre: boolean, inCode: boolean): void {
  if (!node.children) return;
  const pre = inPre || (node.type === 'element' && node.tagName === 'pre');
  const code = inCode || (node.type === 'element' && node.tagName === 'code');
  const children: Node[] = [];
  for (const child of node.children) {
    if (child.type === 'text' && code && !pre && child.value && mayHoldFlag(child.value)) children.push(...split(child.value));
    else {
      walk(child, pre, code);
      children.push(child);
    }
  }
  node.children = children;
}

export default function rehypeCodeFlags() {
  return (tree: Node): void => walk(tree, false, false);
}
