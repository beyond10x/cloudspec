// A remark plugin of the docs: a format page of a layer (docs/layers/<layer>.md) opens with a link to
// the building-block page of that layer, which `cloudspec reference` generates (website/generated/
// blocks/), so the reader goes from the format to the blocks in one click. The links are added here
// and not written in the page: the block pages exist only in a built site, and the Markdown files
// link only to files of the repository (scripts/check-links.sh).

import path from 'node:path';
import {fileURLToPath} from 'node:url';

// The repository root, found from this file (website/src/) and not passed as an option: the options
// of a docs plugin are serialized into the client bundle, and an absolute path there is a path of
// the machine that built the site.
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

interface Node {
  type: string;
  depth?: number;
  value?: string;
  url?: string;
  children?: Node[];
}

export interface Options {
  /**
   * Per format page, a path relative to the repository root, its block pages: [title, path of the
   * page on the site without the base URL].
   */
  pages: Record<string, [string, string][]>;
}

export default function remarkBlockLinks(options: Options) {
  return (tree: Node, file: {path?: string}): void => {
    if (!file.path || !tree.children) return;
    const key = path.relative(root, file.path).split(path.sep).join('/');
    const links = options.pages[key];
    if (!links) return;
    const children: Node[] = [{type: 'text', value: 'Blocks of this layer: '}];
    links.forEach(([title, route], i) => {
      if (i > 0) children.push({type: 'text', value: ' and '});
      children.push({type: 'link', url: route, children: [{type: 'text', value: title}]});
    });
    children.push({type: 'text', value: '.'});
    const heading = tree.children.findIndex((n) => n.type === 'heading' && n.depth === 1);
    tree.children.splice(heading + 1, 0, {type: 'paragraph', children});
  };
}
