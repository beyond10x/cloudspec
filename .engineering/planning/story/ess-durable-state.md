---
format: aep.planning-md/3
id: story:ess-durable-state
kind: story
status: implemented
title: An ess runtime keeps its state on a volume of its own
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T02:04:36Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T02:04:36Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T02:04:36Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

An `ess_system` part rendered to Kubernetes can keep its state across restarts on a volume, so a
runtime that needs durable state (for example to deliver events at least once) can run from the
generated manifests, and the event delivery of `story:ess-runtime-companion` is no longer refused.

Found 2026-11-30 while building `story:ess-runtime-companion`: the Kubernetes form keeps no state,
so every `events` entry is refused with `ess_events_state_not_durable`.

## Acceptance

- The `ess_runtime` contract states durable state as an optional field: given a state directory,
  the runtime keeps the state of every component bound to durable storage there, one runtime per
  directory (a second runtime on it is refused by the runtime); which components are durable is
  the system's and the runtime's configuration, not cloudspec's.
- The binding's `ess_runtime.<part>.state: {size, storage_class?}` makes `generate kubernetes`
  write a PersistentVolumeClaim of that size (and class when given), mount it read-write in the
  runtime container at one fixed path, and set `CLOUDSPEC_ESS_STATE_DIR` to that path; the
  Deployment then has one replica and the `Recreate` strategy, so two pods never hold the
  directory at once.
- Refused by name: a `size` that is no Kubernetes quantity, a `storage_class` that is no DNS
  subdomain, and a part with `state` whose replicas are more than one (or that varies replicas).
- With `state` given, an `events` entry is accepted and the Deployment carries
  `CLOUDSPEC_ESS_EVENTS_URL`, `CLOUDSPEC_ESS_EVENTS` and (when given)
  `CLOUDSPEC_ESS_EVENTS_TIMEOUT_MS`; without `state` it stays refused
  (`ess_events_state_not_durable`), naming the `state` field that would allow it.
- Goldens of the ess fixtures with `state` and `events` show the claim, the mount, the strategy,
  the state variable and the event variables; the coverage names each.
