import type {ReactNode} from 'react';
import Layout from '@theme/Layout';
import Link from '@docusaurus/Link';
import useBaseUrl from '@docusaurus/useBaseUrl';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import {usePluginData} from '@docusaurus/useGlobalData';
import {ProductLanding, ProductSection} from '@beyond10x/docs-system/product';
import {
  landingDescription,
  landingTitle,
  type ProductLandingData,
} from '@beyond10x/docs-system/product-data';
import type {ProductId} from '@beyond10x/docs-system/product-palette';
import landingJson from '@site/product.json';

const landing = landingJson as unknown as ProductLandingData;

/** The architecture drawn on the landing page, one of architectures/ (scripts/site.sh draws it). */
const DRAWN = 'journeys';

/**
 * The landing page: product.json drawn by the docs-system product template, as its
 * ProductLandingPage does, and below it one rendered architecture. The data is imported here
 * rather than passed as withProductSite's `landing` option, because that option registers the
 * data under its absolute path on the build machine and the path then ships in the bundle.
 */
export default function Home(): ReactNode {
  const {siteConfig} = useDocusaurusContext();
  const current = (usePluginData('b10x-product-site') as {product?: ProductId} | undefined)?.product;
  const drawn = useBaseUrl(`/architectures/${DRAWN}`);
  return (
    <Layout
      title={landingTitle(landing.product, siteConfig.title)}
      description={landingDescription(landing.product)}
      wrapperClassName="b10x-product-page">
      <main id="b10x-product-main">
        <ProductLanding data={landing} current={current} />
        <div className="b10x-product">
          <ProductSection
            id="drawn"
            number={landing.sections.length + 1}
            eyebrow="Drawn"
            title="An architecture, layer by layer."
            lede={`architectures/${DRAWN}.yaml as render html draws it: a band per layer, the parts with their ports and the links between them. Drag to move it, zoom with its buttons, select a node to follow its edges.`}>
            <iframe
              src={drawn}
              title={`architectures/${DRAWN}.yaml, drawn by cloudspec render html`}
              loading="lazy"
              style={{
                width: '100%',
                height: 720,
                border: '1px solid rgba(127, 127, 127, 0.35)',
                borderRadius: 8,
              }}
            />
            <p>
              <Link to="/docs/architectures">Every architecture, drawn</Link>
            </p>
          </ProductSection>
        </div>
      </main>
    </Layout>
  );
}
