---
format: aep.planning-md/3
id: story:workload-ports
kind: story
status: draft
title: 'Workload ports: a workload declares in and out ports by kind, contract and version, never a transport'
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
- depends_on: story:contract-needs
- informed_by: epic:runtimes
- informed_by: story:protocol-media-session
scope:
- confidence: inferred
  path: architectures
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/5-workloads/workloads.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
- confidence: inferred
  path: crates/cloudspec
revision: 2
---
## Epic

Decomposes `epic:building-blocks`: the workload port, the construct by which a workload of layer 5
says what it accepts and what it needs, naming a contract and never a transport, an engine or a
provider.

## Context

- Input: a consumer, the planning of a multi-tenant product, sent its port list in neutral terms.
  Each port has a name, a direction, a kind, a contract with a version, and required or optional.
  In: a transport-neutral session (media, text or request) with the commands on the live session;
  a public channel by protocol, only on edge workloads, with a certificate when public; typed
  commands from a gateway workload grouped by caller role; events from a stream by name and
  version. Out: a contract another workload provides; events published to a stream; a managed
  service by contract and mode; a secret by name; metered usage sent to a metering workload; a
  metric series by qualified id that scaling may read. A transport is chosen per deployment, never
  by the workload.
- Design: `docs/layers.md` § 5 Workload ports (fields, in-kinds `session`, `public_channel`,
  `command`, `event`; out-kinds `use`, `publish`, `need`, `secret`, `usage`, `metric`; links and
  bindings). The out-kind `need` is the contract need of § Contract needs (`story:contract-needs`),
  not a second construct.
- The `session` kind names a session block of layer 0: `media_session`
  (`story:protocol-media-session`), or a text or request session block that `epic:protocols` adds.
  The `event` and `publish` kinds meet through a `stream` need (`story:contract-stream`).
- These are the workload ports `epic:runtimes` names. Their resolution rules and refusal names
  (`use_unresolved`, `session_without_channel`, `contract_not_accepted`, `public_channel_off_edge`,
  `certificate_missing`) are `story:port-resolution-check`, not this story.

## Scope

- `blocks/5-workloads/workloads.yaml`: the value type of a workload port (name, direction, kind,
  contract with major version, required), the in-kinds and out-kinds, the list of ports on a
  workload; the `need` kind holds a `cloud.contract_need` value.
- `blocks/0-protocols/shared.yaml`: identifiers and value types; the domain in
  `blocks/system.yaml` and `blocks/ess-inputs.yaml` (shared by every block story; such stories
  merge one after another).
- The architecture format and the checker (`crates/cloudspec`, `story:checker-json`): ports on a
  workload part, and `from_port` and `to_port` on a link. One example architecture under
  `architectures/` with one port of each kind, and one broken architecture per new format rule
  under `architectures/broken/`.
- Out of scope: the resolution rules (`story:port-resolution-check`), the text and request session
  blocks (`epic:protocols`), the `stream` and `model_endpoint` contracts
  (`story:contract-stream`, `story:contract-model-endpoint`), bindings of transports
  (`epic:runtimes`).

## Acceptance

- Given `blocks/` at this story's commit, `ess specify validate --path blocks --strict-requires`
  exits 0, and `ess specify compile --path blocks --format json` lists the workload port type with
  the fields name, direction, kind, contract, version and required, the in-kinds `session`,
  `public_channel`, `command`, `event` and the out-kinds `use`, `publish`, `need`, `secret`,
  `usage`, `metric`, where before none existed.
- An example architecture with a workload that declares one port of each of the ten kinds (the
  `need` port on `key_value_store` with a floor) and a link with `from_port` and `to_port` gives
  `"valid": true` from `cloudspec check --json`.
- Each of these gives `"valid": false` with one violation of its own rule, whose message names the
  part and the port: an in port of an out-kind (`port_kind_direction`), two ports of one workload
  with the same name (`port_name_duplicate`), a port carrying a `transport` field
  (`port_transport_named`).
- The test step stays within 60 s per test and 120 s for the step; a pool job over 10 minutes is
  killed.
