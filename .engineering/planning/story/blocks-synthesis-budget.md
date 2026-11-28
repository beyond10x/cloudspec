---
format: aep.planning-md/3
id: story:blocks-synthesis-budget
kind: story
status: draft
title: Conformance synthesis of blocks/ within budget
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 3
---
## Epic

Decomposes `epic:building-blocks`: a consumer that vendors `blocks/` can synthesize its conformance suite within the test budget.

## Context

- Measured 2026-11-28: `ess verify conform synthesize --path blocks --target ir` (ess 0.99.2) over `blocks/` at 9c5417d (19 domain files) did not finish within 900 s. A runtime that vendors the blocks reports its own synthesis over 12 domains now ends at its 1,800 s limit, against about 80 s per domain before vendoring.
- cloudspec's gate never synthesizes, so no number existed before. The rule of the organisation: an expensive product is made once, in a `slow` lane, and a single test step stays under 120 s.

## Acceptance

- The domain or construct that makes synthesis slow is named, with the two times of a `git bisect` or a per-domain timing, in this story.
- After the fix, synthesis of `blocks/` ends in a time recorded here, and a `slow` lane task `task slow:synthesize` runs it only when `blocks/` changed and compares the suite with a committed digest.

## Findings (2026-11-28, ess 0.99.2, one thread)

- `one_time_response` disclosure scenarios: one per secret source, command outcome and granted actor; most end in failed witness searches. Declarations at `blocks/2-infrastructure/infrastructure.yaml` (ProvisionNode, ProvisionPoolNode, IssueJoinToken) and `blocks/6-platform/identity.yaml` (ExchangeToken). Subset of shared, scope, infrastructure, topology, artifacts: 11.2 s with them, 3.2 s without. Adding inventory, resources, claims: over 120 s with them, 22.1 s without.
- `cloud.claims.DeclareClaim` (`blocks/5-workloads/claims.yaml`): guards reading a resource class row and a unit row together; either group alone about 8.5 s, both 22.1 s on the second subset.
- The full `blocks/` without the four declarations still ran past 300 s: the rest grows faster than its size. Reported to the ess maintainers; dropping `one_time_response` would drop a guarantee and waits for their answer.
- Next here: split the unit checks of DeclareClaim into a step command.
- `PlanFromSource` and the Optional translator (story:cloudspec-source-without-translator, commit f7b9312): a minimal subset (shared, scope, deployments, stand-in artifacts and architecture) went from 1.60-1.65 s to 3.72-3.92 s, 3 runs each. About +0.5 s from the Optional input and the digests, +0.35 s per new refusal of SubmitDeploymentSource, +1.1 s from a second command that creates a Plan. The 10 % bound of that story moved here; the full subset ran past 300 s before the change.
