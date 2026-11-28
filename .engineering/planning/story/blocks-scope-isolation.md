---
format: aep.planning-md/3
id: story:blocks-scope-isolation
kind: story
status: implemented
title: A command refuses a row of another scope
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T11:32:50Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T11:32:50Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T11:32:50Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: every command that names a row of another entity refuses a row of another scope, so each implementation of the blocks gets the same isolation.

## Context

- The runtime consumer's adversary pass, 2026-11-28, at a485b7f: `cloud.scheduling.SubmitSchedulingRequest` (`blocks/6-platform/scheduling.yaml`) accepts a request whose `instance_id` names an instance of scope A, sent with scope B and a formation of B. The runtime's own `PlaceInstance` then placed A's instance under B's tenant, quota and claims (test `another_scope_cannot_get_this_scope_s_instance_placed` in the runtime's controllers).
- The runtime fixed it in its own `PlaceInstance` (`instance.scope_id == input.scope_id`); the blocks never had the guard (`git log -S instance-of-other-account -- blocks` is empty). The runtime's earlier spec had `instance-of-other-account` and `formation-not-instances`.

## Acceptance

- `SubmitSchedulingRequest` refuses an instance of another scope with `instance-of-other-scope`, answering like `no-such-instance` (the same error, so a caller learns nothing about other scopes), and refuses an instance that is not of the named formation with `formation-not-instances`.
- A sweep of every command in `blocks/` that takes the id of a row owned by a scope lists each one with its guard or adds the missing guard; the list is in this story with the count before and after.
- `ess specify validate --path blocks --strict-requires` exits 0 and the layer check passes; scenarios pin the two new refusals where synthesis reaches them, otherwise hand-written scenarios do.

## Sweep (unit/layers-clean, commit fb48334)

- Counted: each (command, input) pair whose input is the id of an entity with a `scope_id`, for commands granted to an actor that carries a scope (Client, Translator, ReleaseController): 131 rows plus `SubmitSchedulingRequest.instance_id`.
- Before: 115 guarded (103 direct, 7 through an input already scope-checked, 5 external), 17 missing with `SubmitSchedulingRequest.instance_id`. After: 132 guarded, 0 missing.
- Not counted: 69 rows of commands granted only to actors without a scope (ClusterOperator, EdgeGateway, Instance) or to no actor.
- New `scope_id` input with `not-callers-scope` and `<row>-of-other-scope`: `architecture.AddLink`, `AddToBorder`, `CreateConfig`, `MountConfig`, `SetConfigOverride`, `deployments.RecordCoverageEntry`, `workloads.SetWorkloadReplicas`, `workloads.WakeService` (8 signatures change).
- Subject guard: `deployments.FailTranslation`, `RefuseTranslation`, `RecordPlanResult`. External guard: `deployments.CompleteTranslation`, `services.DeprovisionServiceInstance`, `observability.RemoveTelemetrySink`, `observability.RemoveNotificationTarget` (ESS 0.99.2 refuses a subject guard beside a row-set guard, ESS-COMMAND-009).
- `SubmitSchedulingRequest`: the instance is the consumer's runtime record, so `no-such-instance`, `instance-of-other-scope` (both `NotFound`) and `identity-not-instances` (`RequestMismatch`, with an Optional input `identity`) are external guards, pinned by two hand-written scenarios in `blocks/scenarios/`; synthesis reaches no outcome of this command.
- Synthesis of the scheduling subset: 0.17-0.18 s before, 0.16-0.17 s after.
