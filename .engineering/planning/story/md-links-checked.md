---
format: aep.planning-md/3
id: story:md-links-checked
kind: story
status: implemented
title: No broken link in any Markdown file, held by the gate
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T00:41:20Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T00:41:20Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T00:41:20Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

No Markdown file of the repository has a broken relative link or anchor, and the gate keeps it so.

## Acceptance

- `task check:links` (`scripts/check-links.sh`) checks every tracked `*.md`: inline, image and
  reference links and bare `#anchor` links; the target file must exist and the anchor must match
  a heading slugged as GitHub and the docs site slug it. Code fences and inline code are not
  links; URLs with a scheme are not fetched. A broken link under `.engineering/evidence/` is
  reported and does not fail.
- `scripts/test-links.sh` holds one fixture per case, each seen failing first.
- `task check` runs it, and the gate workflow runs it on every event, so a prose-only pull
  request is checked.
