---
format: aep.planning-md/3
id: story:coverage-placement
kind: story
status: implemented
title: Coverage entries for source parts state packed_in or kept
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T19:56:05Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T19:56:05Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T19:56:05Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: a coverage entry for a source part states in a typed field whether the part was packed into a unit's workload or kept as itself.

## Context

- The runtime consumer, row R123 (2026-11-28, cloudspec main 73bb2b4): a viewer over several packs draws the source parts inside the units of the translated document, read from `cloudspec-coverage/1`. Today a reader compares `object` (`architecture.document.parts.<source id>`) with `to` (`parts.<target id>`) or parses the `note` ("packed in unit ...", "an external dependency ...").

## Acceptance

- Each coverage entry whose `object` is a source part (`architecture.document.parts.<id>`) carries `placement`: `packed_in` (with `unit: <target part id>`) or `kept`; entries for other objects carry none.
- The coverage format version moves (`cloudspec-coverage/2`) if a `cloudspec-coverage/1` reader refuses unknown fields; otherwise it stays and the docs say the field is additive. The choice and its reason are in the commit.
- The coverage format's doc names the field; tests cover a packed part, a kept part, an external part and a volume part.
