---
format: aep.planning-md/3
id: story:workload-config-env-args
kind: story
status: implemented
title: A unit's environment, arguments and secret files reach its workload
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T14:19:05Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T14:19:05Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T14:19:05Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: a bundle unit's configuration reaches the workload it becomes, with secrets by reference only.

## Context

- The runtime consumer's row R107 (2026-11-28, at 721d24d): agenticspec 277e0e5 gives a unit `config: {env: {<name>: <text> | {secret: <name>}}, args: [...]}`. `translate agenticspec` lists it as a loss (`crates/cloudspec/src/translate.rs:284-289`), because the architecture format has no environment or arguments on service and agent workloads (process workloads have `command` and `environment`). The consumer's server takes its allowed host names from one environment variable; without it, it answers 421 to requests that name it by its Service name.
- At 721d24d a workload's `secrets: [<name>]` is written as `envFrom[].secretRef` (every key of the Secret as environment), never mounted as a file; no binding key chooses a mount path. The consumer's next step reads a token from a file a Secret mounts.

## Acceptance

- Service and agent workloads accept `environment: {<NAME>: <text> | {secret: <name>, key?: <key>}}` and `args: [<text>]` (one spelling with the process kind's `environment`), in the format table and `blocks/5-workloads/workloads.yaml`; `translate agenticspec` maps a unit's `config.env` and `config.args` onto them instead of a loss.
- `generate kubernetes` writes `env` (a text as `value`, a secret as `valueFrom.secretKeyRef` with the key, default the variable name) and `args`; never a secret value in the output. The coverage lists each Secret and key the cluster must hold before the roll.
- A workload accepts `secret_files: [{secret: <name>, key?: <key>, path: <abs>}]`; `generate kubernetes` mounts the Secret (or one key of it) read-only at that path; the coverage lists it like an environment secret.
- systemd and weft: environment and args map where the target has a form (systemd `Environment=` for text, `LoadCredential=` or a refusal for a secret, decided and documented), else a refusal by name; a test reaches each.
- Fixtures: the operator-ui bundle's gateway `config` maps with no loss; a neutral architecture with each form gives byte-stable goldens.
