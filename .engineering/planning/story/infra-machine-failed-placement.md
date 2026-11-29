---
format: aep.planning-md/3
id: story:infra-machine-failed-placement
kind: story
status: implemented
title: A failed machine is recorded and an unserved placement refused
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T02:11:10Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T02:11:10Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T02:11:10Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The infrastructure domain records a machine the provider could not make, and refuses a cloud whose
placement no control host serves, so a runtime can serve the machines port (C1) against the model.

## Acceptance

- Command `cloud.infrastructure.RecordNodeMachineFailed {node_id, reason}`, actor ControlPlane,
  moves a node Provisioning -> Gone and emits `NodeMachineFailed {node_id, reason}`. A node in any
  other state is refused as wrong state. Scenarios: a Provisioning node goes Gone; a Ready node is
  refused.
- A binding in `blocks/components.yaml` from `NodeMachineFailed` to
  `cloud.scheduling.RecordScaleRefused` where a scale request of the node's pool is open. Scenario:
  an open scale request is refused after the machine fails.
- The control component has a required setting `placement` (Local | Hosts | Aws | Kubernetes).
  `CreateCloud` has an outcome `placement-not-served` with error `PlacementNotServed`, ordered before
  `created`. Scenarios: a cloud naming the served placement is created; one naming another is
  refused.
- The layer check stays green; no upward reference is added.
