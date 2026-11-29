// A rehype plugin of the docs: in inline code, a flag (`-p`, `--coverage`, `--image-tag`) is put in a
// <span class="cloudspec-flag"> that site.css keeps on one line, so a command wraps at its spaces and
// never right after a dash. Code blocks are left as they are (they do not wrap).

interface Node {
  type: string;
  tagName?: string;
  value?: string;
  properties?: Record<string, unknown>;
  children?: Node[];
}

const FLAG = /((?:^|(?<=[\s[(]))--?[A-Za-z][\w-]*)/;

function split(text: string): Node[] {
  const out: Node[] = [];
  for (const part of text.split(FLAG)) {
    if (part === '') continue;
    if (/^--?[A-Za-z][\w-]*$/.test(part))
      out.push({type: 'element', tagName: 'span', properties: {className: ['cloudspec-flag']}, children: [{type: 'text', value: part}]});
    else out.push({type: 'text', value: part});
  }
  return out;
}

function walk(node: Node, inPre: boolean, inCode: boolean): void {
  if (!node.children) return;
  const pre = inPre || (node.type === 'element' && node.tagName === 'pre');
  const code = inCode || (node.type === 'element' && node.tagName === 'code');
  const children: Node[] = [];
  for (const child of node.children) {
    if (child.type === 'text' && code && !pre && child.value && /--?[A-Za-z]/.test(child.value)) children.push(...split(child.value));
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
