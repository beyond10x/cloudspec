---
format: aep.planning-md/3
id: story:translate-kubernetes-round-3
kind: story
status: implemented
title: translate kubernetes reads a production render without pre-processing
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T19:13:40Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T19:13:41Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T19:13:41Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: `translate kubernetes` reads a production render without the consumer pre-processing it.

## Context

- The production-stack consumer, 2026-11-28, writing its parts with `translate kubernetes` at 514c6d8 (gaps N12, N14 to N18): it dedupes manifests, runs the translator twice to drop refused objects, and loses every node selector on a provider node-group label.
- Core kinds Pod, PodDisruptionBudget and StorageClass are refused as `foreign`.

## Acceptance

- N12: `--node-group-label <key>` (repeatable) names node labels whose value is a pool; a nodeSelector or required node affinity on such a key reads back to `node.pool`.
- N14: a topology spread constraint on `kubernetes.io/hostname` reads back to `spread: {over: node}` (required for `DoNotSchedule`, preferred for `ScheduleAnyway`).
- N15: a duplicate mapping key in a manifest keeps the last value and lists the object and key as a loss; the run goes on.
- N16: `--namespace <name>` sets the scope of objects without a namespace (default stays `default`).
- N17: a refused object no longer stops the run: the architecture is written without it and the coverage lists the refusal; exit 1 still signals that something was refused. A claim whose name is taken by its workload becomes `<workload>-<claim>`; a second collision is refused as before.
- N18: a probe set to null is absent, not a loss.
- Kinds table: Pod reads as a workload of one instance (with a loss naming the missing controller); PodDisruptionBudget maps to the workload's disruption budget if the format has one, otherwise `ignored` with its reason; StorageClass is a binding field or `ignored` with its reason. None stays `foreign`.
- Each line has a synthetic fixture and a test; the round trip stays green.
