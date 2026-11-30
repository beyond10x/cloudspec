---
format: aep.planning-md/3
id: story:workload-process-daemon
kind: story
status: implemented
title: 'A host process workload: kind process, shape daemon, isolation none, reload'
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
- supersedes: story:workload-shape-per-node
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T09:56:26Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T09:56:27Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T10:28:14Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: a host process as a workload, for a consumer that runs on a workstation or a build host rather than in a cluster (consumer gaps 4, 5 and 10, relayed 2026-11-28).

## Context

- The blocks declare `PackageKind::Process` and `ShapeKind::Daemon` (`blocks/5-workloads/workloads.yaml`), but the translator and generators map only kinds `service` and `agent`.
- `IsolationLevel` is `process_sandbox, container, user_kernel, micro_vm` (`blocks/0-protocols/shared.yaml`); the CLI accepts `isolation: none`, so the CLI and the blocks disagree. A daemon that runs jobs as the operating user in their own checkouts needs a declared level `none` (runs as a named user, no sandbox).
- Upgrade in place: a daemon that reloads on a signal and hands running work to the new binary declares `upgrade: reload` (signal named) instead of the default `restart`.

## Acceptance

- `ess specify validate --path blocks --strict-requires` exits 0 with `IsolationLevel` holding `none` and a workload `upgrade` setting `restart | reload {signal}`.
- The architecture check accepts a workload of kind `process`, shape `daemon`, `isolation: none`, `run_as: {user}` and `upgrade: {reload: {signal: HUP}}`, and refuses `isolation: none` without `run_as` (`run_as_missing`).
- `generate kubernetes` refuses a `process` workload by name (`process_no_kubernetes_form`) in coverage, instead of the current generic refusal.

## Consumer notes (2026-11-28)

- `run_as: {user: <name> | deployer}`: `deployer` means the user who deploys, resolved by the runtime at placement (a daemon that runs as the owner of the checkouts it builds).
- `upgrade: reload {signal}` promises the runtime does not restart the process after the signal; the process may hand over open sockets and running work. The architecture check accepts it; a generator with no such form maps it with loss.
