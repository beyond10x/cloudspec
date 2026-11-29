import type {Config} from '@docusaurus/types';
import type * as Preset from '@docusaurus/preset-classic';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {withProductSite} from '@beyond10x/docs-system/product-site';
import rehypeCodeFlags from './src/rehype-code-flags';
import remarkBlockLinks from './src/remark-block-links';
import rehypeTableBreaks from './src/rehype-table-breaks';

// The documentation pages are README.md, docs/*.md and docs/layers/*.md, read in place from the
// repository root.
// Nothing is copied into website/. The table below gives each file its route, its title and the
// header the docs-system theme draws over it (lede, source link); the files themselves stay as
// they are on GitHub. The landing page is src/pages/index.tsx, which draws product.json with the
// docs-system product template.

const siteDir = path.dirname(fileURLToPath(import.meta.url));
const repositoryRoot = path.resolve(siteDir, '..');
const repository = 'https://github.com/beyond10x/cloudspec';
const sourceBase = `${repository}/blob/main/`;
// The pages scripts/site.sh generates (the gallery of architectures and the building-block
// reference), a path of the repository root like the pages above; ignored by git.
const generated = 'website/generated';

// The building-block pages of each format page of a layer (src/remark-block-links.ts).
const blockPages: Record<string, [string, string][]> = {
  'docs/layers/protocols.md': [['0. Protocols blocks', '/docs/blocks/0-protocols']],
  'docs/layers/contracts.md': [['1. Contracts blocks', '/docs/blocks/1-contracts']],
  'docs/layers/infrastructure.md': [
    ['2. Infrastructure blocks', '/docs/blocks/2-infrastructure'],
    ['3. Scope blocks', '/docs/blocks/3-scope'],
  ],
  'docs/layers/resources.md': [['4. Resources blocks', '/docs/blocks/4-resources']],
  'docs/layers/workloads.md': [['5. Workloads blocks', '/docs/blocks/5-workloads']],
  'docs/layers/workload-ports.md': [['5. Workloads blocks', '/docs/blocks/5-workloads']],
  'docs/layers/platform.md': [['6. Platform blocks', '/docs/blocks/6-platform']],
  'docs/layers/edge.md': [['7. Edge blocks', '/docs/blocks/7-edge']],
  'docs/layers/services.md': [['8. Services blocks', '/docs/blocks/8-services']],
  'docs/layers/composition.md': [['9. Composition blocks', '/docs/blocks/9-composition']],
  'docs/layers/translation.md': [['11. Translation blocks', '/docs/blocks/11-translation']],
  'docs/layers/actors.md': [['13. Actors blocks', '/docs/blocks/13-actors']],
};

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
    lede: 'The layers of building blocks, bottom up, the layer rule, and the pages of the format: one per layer or group of layers, and one per topic beside them.',
    toc_max_heading_level: 3,
  },
  'docs/layers/protocols.md': {
    slug: '/layers/protocols',
    title: '0. Protocols',
    lede: 'Layer 0: how bytes reach a part, the listener each protocol block declares, and media sessions.',
  },
  'docs/layers/contracts.md': {
    slug: '/layers/contracts',
    title: '1. Contracts of managed services',
    sidebar_label: '1. Contracts',
    lede: 'Layer 1: what a managed service promises, the contract needs of a part, contract documents and packs, and hosted contracts.',
  },
  'docs/layers/infrastructure.md': {
    slug: '/layers/infrastructure',
    title: '2-3. Infrastructure and scope',
    lede: 'Layers 2 and 3: where things run and who owns them; node requirements, node pools and the placement of a scope.',
  },
  'docs/layers/resources.md': {
    slug: '/layers/resources',
    title: '4. Resources',
    lede: 'Layer 4: volumes, snapshots, filesystems, buckets and artifacts, and the volumes of a workload.',
  },
  'docs/layers/workloads.md': {
    slug: '/layers/workloads',
    title: '5. Workloads',
    lede: 'Layer 5: the fields of a workload that runs in a container: its image, checks, published ports, environment and secrets, shape and scratch directories.',
  },
  'docs/layers/workload-ports.md': {
    slug: '/layers/workload-ports',
    title: '5. Workload ports',
    lede: 'Layer 5: what a workload accepts and what it needs from others, the rules on its ports, frontends and ESS systems.',
  },
  'docs/layers/platform.md': {
    slug: '/layers/platform',
    title: '6. Platform',
    lede: 'Layer 6: scheduling, identity, secrets, observability and limits; the limits and the spread of a workload.',
  },
  'docs/layers/edge.md': {
    slug: '/layers/edge',
    title: '7. Edge and ingress',
    lede: 'Layer 7: endpoints and entry-point certificates; ports and endpoints below HTTP, node addresses and the host network.',
  },
  'docs/layers/services.md': {
    slug: '/layers/services',
    title: '8. Services',
    lede: 'Layer 8: managed services by name, the contracts each fulfils and the engine behind it.',
  },
  'docs/layers/composition.md': {
    slug: '/layers/composition',
    title: '9. Composition, groups and journeys',
    sidebar_label: '9. Composition',
    lede: 'Layer 9: the architecture as data, the groups that gather its parts and the journeys the check follows for single points of failure.',
  },
  'docs/layers/layout.md': {
    slug: '/layers/layout',
    title: 'Layout',
    lede: 'The files of a pack, every field of a cloudspec-architecture/2 document, the answer of the check and the coverage report.',
  },
  'docs/layers/runtimes.md': {
    slug: '/layers/runtimes',
    title: '10. Runtimes and bindings',
    lede: 'Layer 10: the runtimes, the binding of each role, port and need, and the rules of the check that read a binding.',
  },
  'docs/layers/translation.md': {
    slug: '/layers/translation',
    title: '11. Translation',
    lede: 'Layer 11: translators, sources, plans, releases and drift, and the weft submission generate weft writes.',
  },
  'docs/layers/evaluation.md': {
    slug: '/layers/evaluation',
    title: '12. Evaluation',
    lede: "Layer 12: KPI measurements and experiments, and how an architecture's figures predict its load.",
  },
  'docs/layers/measured.md': {
    slug: '/layers/measured',
    title: 'Measured KPIs',
    lede: 'Bind each KPI to the query that measures it, keep a dated snapshot of what the queries answered, and compare it with simulate within a tolerance per KPI.',
  },
  'docs/layers/actors.md': {
    slug: '/layers/actors',
    title: '13. Actors',
    lede: 'Layer 13: who may run each command and read each view of the blocks.',
  },
  'docs/layers/hosts.md': {
    slug: '/layers/hosts',
    title: 'Hosts',
    lede: 'Process workloads, host directories, sockets, data links, scope parity and the systemd units generate systemd writes.',
  },
  'docs/layers/kubernetes-manifests.md': {
    slug: '/layers/kubernetes-manifests',
    title: 'Rendered Kubernetes manifests',
    lede: 'What translate kubernetes reads from a directory of rendered manifests, and the kinds table it decides by.',
  },
  'docs/layers/rendering.md': {
    slug: '/layers/rendering',
    title: 'Rendering by layer',
    lede: 'The page render html draws: one band per layer, regions, marks of the check and the panels beside the graph.',
  },
  'docs/layers/runtime-ports.md': {
    slug: '/layers/runtime-ports',
    title: 'Derived runtime ports',
    lede: 'The ports a runtime must serve for an architecture, derived from the format table, and the ports each generate target serves.',
  },
  'docs/secrets.md': {
    slug: '/secrets',
    title: 'Secrets',
    sidebar_label: 'Secrets in an architecture',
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
  'docs/observability.md': {
    slug: '/observability',
    title: 'Observability',
    lede: 'Logs, metrics and traces as declared signals of an architecture: their stores, their port and how the simulator, the KPIs and the generators read them.',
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
      // A building-block page lists its domains in the table of contents, not the same five
      // sections under each of them: so every domain of a layer stays in view beside the page.
      if (file.startsWith(`${generated}/blocks/`)) {
        return {...result, frontMatter: {toc_max_heading_level: 2, ...result.frontMatter}};
      }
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
          include: [
            'README.md',
            'docs/*.md',
            'docs/layers/*.md',
            `${generated}/*.md`,
            `${generated}/blocks/*.md`,
          ],
          sidebarPath: './sidebars.ts',
          routeBasePath: 'docs',
          // The layer pages of the building blocks keep their number in their id (5-workloads).
          numberPrefixParser: false,
          // A flag in inline code stays whole (src/rehype-code-flags.ts); a name in a table cell
          // breaks only between its parts (src/rehype-table-breaks.ts).
          rehypePlugins: [rehypeCodeFlags, rehypeTableBreaks],
          // A format page of a layer opens with a link to its building-block page.
          remarkPlugins: [[remarkBlockLinks, {pages: blockPages}]],
          // A generated page has no file of its own to edit; its sources are named on it.
          editUrl: ({docPath}) =>
            docPath.startsWith(`${generated}/`) ? undefined : `${repository}/tree/main/${docPath}`,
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
        {to: '/docs/architectures', label: 'Architectures', position: 'left'},
        {to: '/docs/layers', label: 'Format', position: 'left'},
        {to: '/docs/blocks', label: 'Building blocks', position: 'left'},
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
            {label: 'Architectures', to: '/docs/architectures'},
            {label: 'The architecture format', to: '/docs/layers'},
            {label: 'Building blocks', to: '/docs/blocks'},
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
            {label: 'Observability', to: '/docs/observability'},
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
// bundle; they are made relative to the site so no machine path reaches the built site. The
// rendered architectures scripts/site.sh writes are served from generated/static, under
// <baseUrl>architectures/.
export default {
  ...site,
  // Sizes each embedded drawing to its page (src/drawing-frames.ts), marks a table that only fits
  // by breaking its words (src/table-fit.ts), marks each navigation column that fits the screen
  // (src/column-fit.ts), and lays out tables, page headers and the navigation columns (src/site.css).
  clientModules: [
    ...(site.clientModules ?? []),
    './src/drawing-frames.ts',
    './src/table-fit.ts',
    './src/column-fit.ts',
    './src/site.css',
  ],
  staticDirectories: [
    ...(site.staticDirectories ?? []).map((directory) =>
      directory && path.isAbsolute(directory) ? path.relative(siteDir, directory) : directory,
    ),
    'generated/static',
  ],
} satisfies Config;
