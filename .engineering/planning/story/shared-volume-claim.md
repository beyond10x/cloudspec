---
format: aep.planning-md/3
id: story:shared-volume-claim
kind: story
status: implemented
title: A unit's shared volume claim becomes a mounted volume, no claim dropped
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- supersedes: story:shared-volume
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T19:56:05Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T19:56:05Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T19:56:05Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: a unit's volume claim that is not per instance becomes a volume its workload mounts, and no claim is dropped without a line in the coverage.

## Context

- The runtime consumer, row R122 (2026-11-28, cloudspec main 73bb2b4, agenticspec pin 5a7b113): a unit whose runtime part declares `durable_state: true` with `state_writers` gets the claim `<unit>-state`, `per_instance: false`, a `writers` list, size, access and mount. The translator reads a claim only when its name is a part's name (`crates/cloudspec/src/translate.rs`, the `owner.get(pn)` arm), so this claim is never read: `generate kubernetes` writes a Deployment with no volume and no mount, `check kubernetes --dir --declared` answers valid, and the coverage does not list the claim.
- The same unit with a `per_instance: true` claim named after a workspace part becomes a StatefulSet with a claim template and the mount; that path stays.
- `generate kubernetes` maps only a volume `per` a workload today ("only a volume `per` a workload maps in this slice", `generate.rs`).

## Acceptance

- Every entry of a unit's `claims.volumes` is either mapped or listed in the coverage as refused or lost; a test feeds a claim whose name is no part's name and asserts its line.
- A claim with `per_instance: false` (with or without `writers`) maps to a `resources` volume the unit's workload mounts at the claim's `mount`, with its size and access; the writers are parts packed in that workload, so the mapping notes them.
- `generate kubernetes` lowers such a volume to one PersistentVolumeClaim and a volume plus mount in the Deployment's pod; a `read_write_once` volume on a workload with more than one replica is refused by name.
- `check kubernetes --dir --declared` reports a declared shared volume whose claim or mount is missing from the manifests.
- Fixture: the R122 bundle shape (synthetic names); golden files for the translation and the generated manifests.
