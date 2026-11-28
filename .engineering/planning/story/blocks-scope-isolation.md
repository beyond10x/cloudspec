---
format: aep.planning-md/3
id: story:blocks-scope-isolation
kind: story
status: draft
title: A command refuses a row of another scope
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 1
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
