---
format: aep.planning-md/3
id: story:documentation-site
kind: story
status: implemented
title: A documentation site built from the repository
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T22:03:31Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-28T22:03:31Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-28T22:03:31Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

cloudspec has a documentation site built from the repository, like agenticspec's: a Docusaurus
site in `website/` that reads `README.md` and the user pages in `docs/`.

## Acceptance

- `task site` builds the site; a broken link, a broken anchor or a broken markdown link fails the
  build (`onBrokenLinks`, `onBrokenAnchors`, `onBrokenMarkdownLinks` set to `throw`).
- `task site:serve` serves the built site on 127.0.0.1.
- The sidebar holds: what cloudspec is, getting started, the architecture format
  (`docs/layers.md`, one page), commands (`docs/cli.md`), examples, and the design notes.
- `docs/cli.md` lists every rule of the check, in the order of `RULES`; a test fails when a rule
  is missing.
- CI builds the site on a pull request that changes a page it reads (job `site`, workflow
  "Documentation site"); a pull request that changes only `website/`, `*.md` or `.engineering/`
  skips the code gate. `scripts/ci-paths.sh` is the one path list, with cases for both sides of
  both answers.
- Nothing is deployed: publishing waits for the owner.
