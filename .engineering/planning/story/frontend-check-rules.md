---
format: aep.planning-md/3
id: story:frontend-check-rules
kind: story
status: implemented
title: Check rules for frontends, port kinds and nested values
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T20:40:49Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T20:40:49Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T20:40:49Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: the architecture check rules of frontends and workload ports that `story:frontend-web-bundle` and `story:workload-ports` name, now that `cloudspec check` exists.

## Context

- `story:frontend-web-bundle` was delivered for its bundle mapping and Kubernetes lowering in cloudspec#9; its check rule `frontend_use_not_public` was not built, because no architecture check existed then.
- The format table checks one level of fields; nested values (`package.kind`, port kinds) are not checked yet.

## Acceptance

- `cloudspec check` refuses a frontend `use` port whose target is not public (`frontend_use_not_public`), and does not refuse the upstream route of a frontend.
- It refuses an in port of an out-kind (`port_kind_direction`) and a `package.kind` outside the blocks' list (`unknown_value`, with the path).
- One broken fixture per rule.

## Consumer request (2026-11-28)

A catalogue-translating consumer (request C1) checks these rules in its own code until `cloudspec check` runs them: `port_kind_direction`, `port_name_duplicate`, `port_transport_named` and `frontend_use_not_public` are this story's; each is in RULES, has a broken fixture, and is reported by `check --json` under the name docs/layers.md gives it.
