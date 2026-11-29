---
format: aep.planning-md/3
id: story:control-plane-state
kind: story
status: draft
title: 'The control plane state store: kind, schema version, copies and the upgrade rule'
relations:
- decomposes: epic:cloud-placement
revision: 2
---
## Outcome

The cloud's control plane state is declared: where it is stored, in which form and version, how
many copies exist, and how a state written by one version is read by the next. A runtime upgrade
that adds a field never stops the control plane on old rows.

Found 2026-11-29: the runtime's control host stopped at start on its old state file after an
optional field (`NodePool.machine_failure`) was added; the local cloud was rebuilt from an empty
state. The design names the state store once (docs/domain-sketch.md lines 65 and 449: "management
API, scheduler, state store. 1 or 3 replicas"); no block declares it, and the control plane value
was cut from `cloud.infrastructure` (blocks/2-infrastructure/infrastructure.yaml line 6).

## Acceptance

- A block declares the control plane's state store: its kind (an embedded file on one node, a
  replicated store over 3 nodes, an outside store reached through a contract), its schema version,
  its copies, backup and restore with their states, and the node or machine it lives on (epic
  cloud-placement).
- An upgrade rule: a state of schema version N is read by version N+1; an added field is Optional
  or has a default and reads as absent on old rows; a removal or a narrowing needs a declared
  migration with its own states (Started, Done, Failed) and a backup taken before it. Scenarios
  for each.
- A contract `state_store` (operations read, write, snapshot, restore; KPIs) so an outside store can
  play it; listed in the contract table.
- The upgrade rule is checked against a spec diff: an additive change classed compatible by the
  compatibility check must decode old rows; a test with an old row fixture proves it for one entity.
- docs: the platform layer says where the cloud's own state lives and how it is upgraded.
