---
format: aep.planning-md/3
id: story:nested-architecture-translate
kind: story
status: implemented
title: An architecture that nests another translates like a flat one
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:31:24Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T03:31:25Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T03:31:25Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

An architecture that nests another architecture (a block of kind `architecture`, pinned by its
digest) translates and generates like a flat one: its externals and links name the nested parts
as `<module>.<part>`, and every part of the nested architecture becomes a part of the result.

Found 2026-11-30 by the operations-platform adopter: its architecture nests a second one and
references the nested parts by dotted names; translate refused it with `nested_unsupported`,
`external_unknown` and `unknown_link_parts`, so the adopter holds its architecture pin at an
older revision.

## Acceptance

- `translate` accepts a block `architecture` pinned by digest; a nested architecture whose digest
  does not match its pin is refused by name (the module and both digests).
- A link's `from`/`to` and an external's reference may name `<module>.<part>`; the check resolves
  each against the nested architecture; a dotted name that names no nested part is refused as
  `unknown_link_parts` (links) or `external_unknown` (externals), naming the module and the part.
- The parts of a nested architecture are generated under their RFC 1123 label of
  `<module>-<part>`; a clash with another part is `part_name_collision`.
- A link that crosses into the nested architecture yields the same network rules as a link
  between two parts of a flat architecture.
- A fixture with one nested architecture and links across the boundary is translated and
  generated for kubernetes into goldens; a planted defect (the nested parts dropped) fails a test.
