---
format: aep.planning-md/3
id: story:ess-system-kubernetes-form
kind: story
status: implemented
title: An ess_system part generates Kubernetes manifests that run it
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T19:11:36Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T19:11:36Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T19:11:36Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

An architecture with an `ess_system` part generates Kubernetes manifests that run it: the runtime
bound to its `ess_runtime` need, by image digest, loads the system's files, gets its environment,
accepts calls only through the trusted-caller header, and is probed without a caller.

Found 2026-11-29 by the enterprise-planning consumer: `generate kubernetes` refuses an `ess_system`
part (`ess_system_no_kubernetes_form`, `crates/cloudspec/src/generate.rs:78-80`), so it deploys one
by hand-translating the part into an ordinary workload, with the system files in a 673 KB
ConfigMap, the environment and a trusted-caller Secret referenced by name.

## Acceptance

- The binding of the `ess_runtime` need gives the runtime's image by digest (the form a binding
  already uses for built images); without it `generate kubernetes` refuses by name, as for an
  unprovided image today.
- The system files reach the runtime in one of two forms the binding names: a local directory
  that `generate` packs into ConfigMaps of at most 1 MiB each (refused by name above a stated
  total), or an artifact by digest mounted as an image volume; the coverage report says which, and
  that a ConfigMap over the client-side apply annotation limit needs a server-side apply.
- The part's `configuration` becomes the runtime's environment (values from the part, required
  entries from the binding, refused by name when missing); `secrets` are Secret references by name,
  never values.
- The trusted-caller header name and the Secret holding its value come from the binding; the
  manifests reference the Secret by name and carry no value.
- Liveness and readiness probes use paths of the `ess_runtime` contract that need no caller; the
  contract document states them.
- `replicas` and `scale` map as for a `service`. Golden manifests for one directory-form and one
  artifact-form case; `ess_system_no_kubernetes_form` is removed from the rules where it no longer
  applies.
- No runtime product, image or registry is named in the repository; fixtures use made-up names.
