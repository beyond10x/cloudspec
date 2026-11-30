---
format: aep.planning-md/3
id: story:coverage-rename-one-entry
kind: story
status: implemented
title: A translated object has one coverage entry, its rename a field of it
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T09:04:19Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T09:04:19Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T09:04:19Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A translated object whose name is lowered to an RFC 1123 label has one coverage entry, carrying
the rename as a field of it, so a reader counts each source object once.

Found 2026-11-30 by an adopter on 27da731: the translate coverage lists 22 objects twice, as one
`mapped` entry and one rename entry, for part names that are no label.

## Acceptance

- `translate agenticspec` (and every translator that lowers a name) writes one coverage entry per
  source object; a lowered name is a field of that entry (the old name and the label), not an
  entry of its own; the entry keeps the status it had (`mapped`, or `mapped_with_loss` with the
  loss note of the rename).
- A test fails when any object appears twice in a coverage; the goldens show one entry per object.
- The coverage format's documentation names the field; a consumer that read the separate rename
  entry is told in the docs where the rename now is.
