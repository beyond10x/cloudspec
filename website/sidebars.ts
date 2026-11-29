import type {SidebarsConfig} from '@docusaurus/plugin-content-docs';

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
      items: ['docs/vision', 'docs/boundary', 'docs/platform-ports'],
    },
  ],
};

export default sidebars;
