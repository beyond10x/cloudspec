import type {Config} from '@docusaurus/types';
import type * as Preset from '@docusaurus/preset-classic';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {withProductSite} from '@beyond10x/docs-system/product-site';

// The documentation pages are README.md and docs/*.md, read in place from the repository root.
// Nothing is copied into website/. The table below gives each file its route, its title and the
// header the docs-system theme draws over it (lede, source link); the files themselves stay as
// they are on GitHub. The landing page is src/pages/index.tsx, which draws product.json with the
// docs-system product template.

const siteDir = path.dirname(fileURLToPath(import.meta.url));
const repositoryRoot = path.resolve(siteDir, '..');
const repository = 'https://github.com/beyond10x/cloudspec';
const sourceBase = `${repository}/blob/main/`;

interface Page {
  slug: string;
  title: string;
  sidebar_label?: string;
  lede: string;
  toc_max_heading_level?: number;
}

const pages: Record<string, Page> = {
  'README.md': {
    slug: '/',
    title: 'What cloudspec is',
    sidebar_label: 'What cloudspec is',
    lede: 'The specification level for infrastructure and cloud architectures, and the intermediate representation between their formats.',
  },
  'docs/getting-started.md': {
    slug: '/getting-started',
    title: 'Getting started',
    lede: 'Build the cloudspec command, check an architecture, generate and translate.',
  },
  'docs/layers.md': {
    slug: '/layers',
    title: 'The architecture format',
    sidebar_label: 'The architecture format',
    lede: 'The layers of building blocks, bottom up, and every field of a cloudspec-architecture/1 document.',
    toc_max_heading_level: 3,
  },
  'docs/secrets.md': {
    slug: '/secrets',
    title: 'Secrets',
    lede: 'How an architecture names a secret, how each target delivers it, and the life of a secret from its backend to its deletion.',
  },
  'docs/cli.md': {
    slug: '/cli',
    title: 'Commands',
    lede: 'Every cloudspec command, its options, its output and its exit codes, and the rules of the check.',
  },
  'docs/examples.md': {
    slug: '/examples',
    title: 'Examples',
    lede: 'The hand-written architectures and what each one shows.',
  },
  'docs/vision.md': {
    slug: '/vision',
    title: 'Vision',
    lede: 'The capabilities cloudspec aims at, each with what exists today and what is missing.',
  },
  'docs/boundary.md': {
    slug: '/boundary',
    title: 'Boundary',
    lede: 'What cloudspec takes from weft and ESS, and what stays there.',
  },
  'docs/platform-ports.md': {
    slug: '/platform-ports',
    title: 'Platform ports',
    lede: 'The capabilities a runtime needs from the place it runs, in a node layer and a cloud layer.',
  },
};

const config: Config = {
  title: 'cloudspec',
  tagline: 'Infrastructure and cloud architectures as a checked specification.',

  future: {v4: true},
  url: 'https://beyond10x.github.io',
  baseUrl: '/cloudspec/',
  organizationName: 'beyond10x',
  projectName: 'cloudspec',
  deploymentBranch: 'gh-pages',
  trailingSlash: false,
  onBrokenLinks: 'throw',
  onBrokenAnchors: 'throw',

  markdown: {
    format: 'detect',
    hooks: {onBrokenMarkdownLinks: 'throw'},
    parseFrontMatter: async (params) => {
      const result = await params.defaultParseFrontMatter(params);
      const file = path.relative(repositoryRoot, params.filePath).split(path.sep).join('/');
      const page = pages[file];
      if (!page) return result;
      return {
        ...result,
        frontMatter: {
          ...result.frontMatter,
          ...page,
          source: file,
          source_url: sourceBase + file,
        },
      };
    },
  },
  i18n: {defaultLocale: 'en', locales: ['en']},

  presets: [
    [
      'classic',
      {
        docs: {
          path: '..',
          include: ['README.md', 'docs/*.md'],
          sidebarPath: './sidebars.ts',
          routeBasePath: 'docs',
          editUrl: `${repository}/tree/main/`,
        },
        blog: false,
      } satisfies Preset.Options,
    ],
  ],

  themeConfig: {
    navbar: {
      title: 'cloudspec',
      items: [
        {to: '/docs/getting-started', label: 'Getting started', position: 'left'},
        {to: '/docs/layers', label: 'Format', position: 'left'},
        {to: '/docs/cli', label: 'Commands', position: 'left'},
        {to: '/docs/examples', label: 'Examples', position: 'left'},
        {href: repository, label: 'GitHub', position: 'right'},
      ],
    },
    footer: {
      links: [
        {
          title: 'Documentation',
          items: [
            {label: 'What cloudspec is', to: '/docs/'},
            {label: 'Getting started', to: '/docs/getting-started'},
            {label: 'The architecture format', to: '/docs/layers'},
            {label: 'Commands', to: '/docs/cli'},
            {label: 'Examples', to: '/docs/examples'},
          ],
        },
        {
          title: 'Design notes',
          items: [
            {label: 'Vision', to: '/docs/vision'},
            {label: 'Boundary', to: '/docs/boundary'},
            {label: 'Platform ports', to: '/docs/platform-ports'},
          ],
        },
        {
          title: 'Project',
          items: [
            {label: 'Source', href: repository},
            {label: 'README', href: `${sourceBase}README.md`},
          ],
        },
      ],
      copyright: 'A beyond10x project · Apache-2.0 · built with Docusaurus and the docs-system product template.',
    },
  } satisfies Preset.ThemeConfig,
};

const site = withProductSite(config, {mark: 'C'});

// withProductSite adds its static directories as absolute paths, which the build would ship in its
// bundle; they are made relative to the site so no machine path reaches the built site.
export default {
  ...site,
  staticDirectories: site.staticDirectories?.map((directory) =>
    directory && path.isAbsolute(directory) ? path.relative(siteDir, directory) : directory,
  ),
} satisfies Config;
