import type {SidebarsConfig} from '@docusaurus/plugin-content-docs';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';

/**
 * The pages scripts/site.sh generates into website/generated/ (task site): the gallery of
 * architectures and one page of building blocks per layer, in layer order. The build stops when
 * they are missing rather than drop them.
 */
const generated = path.join(path.dirname(fileURLToPath(import.meta.url)), 'generated');
if (!fs.existsSync(path.join(generated, 'blocks', 'index.md'))) {
  throw new Error('website/generated/ is missing: build the site with task site (scripts/site.sh)');
}
// A layer too large for one page has more (5-workloads, 5-workloads-2): they follow its first page
// in order, by the part number at the end of the file name.
const part = (file: string) => parseInt(/-([0-9]+)\.md$/.exec(file)?.[1] ?? '1', 10);
const layerPages = fs
  .readdirSync(path.join(generated, 'blocks'))
  .filter((file) => /^[0-9]+-.*\.md$/.test(file))
  .sort((a, b) => parseInt(a, 10) - parseInt(b, 10) || part(a) - part(b))
  .map((file) => `website/generated/blocks/${file.replace(/\.md$/, '')}`);

/**
 * Document ids are the repository paths of the Markdown files, without `.md`. A command's entry
 * links its section of the page Commands (docs/cli.md), and the build fails when that anchor is
 * gone.
 */
const command = (label: string, anchor: string) => ({
  type: 'link' as const,
  label,
  href: `/docs/cli#${anchor}`,
});

/** A category of format pages (docs/layers/), open by default. */
const group = (label: string, pages: string[]) => ({
  type: 'category' as const,
  label,
  collapsed: false,
  items: pages.map((page) => `docs/layers/${page}`),
});

const sidebars: SidebarsConfig = {
  docsSidebar: [
    'README',
    'docs/getting-started',
    'website/generated/architectures',
    {
      type: 'category',
      label: 'The architecture format',
      collapsed: false,
      link: {type: 'doc', id: 'docs/layers'},
      items: [
        group('The bottom of the stack', ['protocols', 'contracts']),
        group('Where things run', ['infrastructure', 'resources']),
        group('Workloads', ['workloads', 'workload-ports', 'platform']),
        group('Reaching the parts', ['edge', 'services']),
        group('The composition and above', [
          'composition',
          'layout',
          'runtimes',
          'translation',
          'evaluation',
          'measured',
          'actors',
        ]),
        group('Sources, targets and outputs', [
          'hosts',
          'kubernetes-manifests',
          'rendering',
          'runtime-ports',
        ]),
      ],
    },
    'docs/secrets',
    {
      type: 'category',
      label: 'Building blocks',
      collapsed: true,
      link: {type: 'doc', id: 'website/generated/blocks/index'},
      items: layerPages,
    },
    {
      type: 'category',
      label: 'Commands',
      collapsed: false,
      link: {type: 'doc', id: 'docs/cli'},
      items: [
        {
          type: 'category',
          label: 'The check and its rules',
          collapsed: false,
          items: [
            command('check', 'check'),
            command('Rules of the check', 'rules-of-the-check'),
            command('check kubernetes', 'check-kubernetes'),
          ],
        },
        {
          type: 'category',
          label: 'Generate',
          collapsed: false,
          items: [
            command('kubernetes', 'generate-kubernetes'),
            command('systemd', 'generate-systemd'),
            command('weft', 'generate-weft'),
          ],
        },
        {
          type: 'category',
          label: 'Translate',
          collapsed: false,
          items: [
            command('agenticspec', 'translate-agenticspec'),
            command('kubernetes', 'translate-kubernetes'),
          ],
        },
        command('Simulate', 'simulate'),
        command('Render', 'render-html'),
      ],
    },
    'docs/examples',
    {
      type: 'category',
      label: 'Design notes',
      collapsed: true,
      items: ['docs/vision', 'docs/boundary', 'docs/platform-ports', 'docs/observability'],
    },
  ],
};

export default sidebars;
