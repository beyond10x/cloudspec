// The MDX components of the theme, with one change: an inline code span whose text carries <wbr>
// break points (src/rehype-table-breaks.ts puts them into table cells) or whose flags are kept whole
// (<span class="cloudspec-flag">, src/rehype-code-flags.ts) stays an inline code span.
// The theme takes any code element with a child that is not a string for a code block.

import React, {type ComponentProps, type ReactNode} from 'react';
import MDXComponents from '@theme-original/MDXComponents';

const Base = MDXComponents.code as (props: ComponentProps<'code'>) => ReactNode;

function Code(props: ComponentProps<'code'>): ReactNode {
  const children = React.Children.toArray(props.children);
  const broken =
    children.some((c) => typeof c !== 'string') &&
    children.every(
      (c) =>
        (typeof c === 'string' && !c.includes('\n')) ||
        (React.isValidElement(c) && c.type === 'wbr') ||
        (React.isValidElement<{className?: string}>(c) && c.type === 'span' && c.props.className === 'cloudspec-flag'),
    );
  return broken ? <code {...props} /> : <Base {...props} />;
}

export default {...MDXComponents, code: Code};
