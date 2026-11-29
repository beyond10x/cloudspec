// A token of a highlighted code block, with each flag (`--coverage`) of its text in a
// <span class="cloudspec-flag"> that site.css keeps on one line (src/code-flags.ts): a long command
// wraps at its spaces, never right after a dash, and the block does not scroll sideways.

import React, {type ReactNode} from 'react';
import Token from '@theme-original/CodeBlock/Line/Token';
import type {Props} from '@theme/CodeBlock/Line/Token';
import {flagParts, mayHoldFlag} from '../../../../code-flags';

export default function CodeBlockLineToken(props: Props): ReactNode {
  const {children} = props;
  if (typeof children !== 'string' || !mayHoldFlag(children)) return <Token {...props} />;
  return (
    <Token {...props}>
      {flagParts(children).map((part, i) =>
        part.flag ? (
          <span key={i} className="cloudspec-flag">
            {part.text}
          </span>
        ) : (
          part.text
        ),
      )}
    </Token>
  );
}
