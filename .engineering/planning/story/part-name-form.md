---
format: aep.planning-md/3
id: story:part-name-form
kind: story
status: implemented
title: Part names that no target can carry are refused or derived
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T13:24:48Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T13:24:48Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T13:24:48Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A part name that no target can carry is caught by the check, and `translate kubernetes` writes a
workload with a dotted or long name under a derived name, as it does for Secret names. So
`generate kubernetes` never writes a container name or label value a cluster rejects.

Found 2026-11-29: a Deployment named `web.v2`, or with a 77-character name, translates (exit 0),
checks (exit 0, no violation) and generates (exit 0) a container name and an
`app.kubernetes.io/name` value that a cluster refuses (a container name has no dot and at most 63
characters; a label value at most 63).

## Acceptance

- Rule `part_name_form`: a part name that is not an RFC 1123 label (lower case letters, digits and
  `-`, at most 63, starting and ending with a letter or digit) is refused at the part, with a
  broken example `architectures/broken/part_name_form.yaml`, a row in docs/cli.md and in
  kpis/catalogue.yaml. Every existing architecture and fixture still checks.
- `translate kubernetes` derives the part name of such a workload the same way as a Secret name
  (dots to `-`, over 63: 54 characters, `-`, 8 hex of its SHA-256), records a loss with
  `renamed: {kind, original, label}`, and every link and reference uses the derived name; two
  workloads on one name are refused by name (`part_name_collision`).
- Tests red first; golden outputs; docs (the Kubernetes source, the check rules).
