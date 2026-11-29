---
format: aep.planning-md/3
id: story:reference-pages-bounded
kind: story
status: active
title: Generated reference pages stay under a size bound so the UI step stays flat as blocks grow
relations:
- serves: vision:cloudspec
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T17:17:37Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T19:11:36Z", actor: "human:operator", revision: 3}
---
## Outcome

The UI check's timed step stays flat as `blocks/` grows: no generated reference page grows past a
fixed size, and the step's time no longer rises with each block a unit adds.

Found 2026-11-29: the step ran 78.7, 100.3, 89.5, 107.4 and 121.5 s across five integrations;
axe's color-contrast rule is linear in text nodes and the generated `blocks-N` pages hold up to
9,761 elements (blocks-5: 12.1 s light, 9.1 s dark). Writing each `name: type` pair as one code
span bought room; it does not stop the growth.

## Acceptance

- `cloudspec reference` splits a layer's page per block family (or per domain) so one page's
  element count stays under a stated bound; the index links every page; anchors and links of the
  site still resolve.
- A test generates a reference over `blocks/` with a synthetic extra domain and shows no page
  exceeds the bound and the largest page's element count is unchanged.
- The UI step's time per page is flat with page count growth; the total is measured before and
  after on the same host, with the load average.
- The same axe rules, layout assertions, viewports and themes run on every page; no sampling.
- The step total is cut by fewer nodes per page (smaller generated pages, no repeated markup); no worker, shard or timeout change.
