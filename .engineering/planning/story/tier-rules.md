---
format: aep.planning-md/3
id: story:tier-rules
kind: story
status: implemented
title: Tiers hold links to declared reach, no skipped tier, and every end in a tier under strict
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T14:43:06Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T14:43:07Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T14:43:07Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

An architecture's tiers hold its links to the boundaries a user declares: a link may not skip a
tier unless allowed, may reach only the tiers a tier lists, and under `--strict` every end of a
link sits in a tier, so a drawing in tier bands and the check agree on what may talk to what.

Asked 2026-11-30 by the owner (user-defined layers with checked boundaries and directions).

## Acceptance

- A tier may list `reaches: [<tier>...]`; a link from a part of that tier to a part of a tier not
  listed is refused by name (proposal `tier_reach`), naming both tiers.
- Without `reaches`, a link that skips one or more tiers downward is refused (proposal
  `tier_skip`) when the document sets `tiers_strict: true`; otherwise it passes as today.
- Under `cloudspec check --strict`, a link with an end of no tier in a document with tiers is a
  warning by name (proposal `tier_missing`).
- Each rule has a broken architecture, a row in `docs/cli.md`, a KPI row; `docs/layers/composition.md`
  § Tiers states the rules; `render html` draws an allowed-reach list in the Tiers panel.
