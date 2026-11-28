---
format: aep.planning-md/3
id: story:remote-contract-verify
kind: story
status: implemented
title: A hosted contract's operations verified against its ESS domain at a revision
relations:
- decomposes: epic:service-contracts
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T21:45:19Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T21:45:19Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T21:45:19Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:service-contracts`: a hosted contract's operations are verified against its ESS domain at a revision.

## Context

- A catalogue-translating consumer (request C5, 2026-11-28): a `from` in the form `<repository>@<revision>:<path>` is refused as `contract_remote_unsupported`; docs/layers.md says nothing checks that the named commands, events and views exist in the domain.

## Acceptance

- `cloudspec check --repositories <dir>` resolves `<repository>@<revision>:<path>` against a local clone `<dir>/<repository>` at that revision (read with git, no network); a missing clone or revision is refused by name; without the flag the form stays `contract_remote_unsupported`.
- For a local or resolved domain, each command, event and view the contract names must exist in the compiled domain; a missing one is refused by name with the domain path and revision.
- The tests use a git repository the test creates; no network.
