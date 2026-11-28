---
format: aep.planning-md/3
id: story:weft-environment-and-args
kind: story
status: implemented
title: generate weft maps environment text values and args once weft takes them
relations:
- decomposes: epic:realization
- serves: vision:cloudspec
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T18:32:11Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T18:32:11Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T18:32:11Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:realization`: a unit's environment text values and arguments reach a weft workload instead of being refused.

## Context

- `generate weft` refuses a service or agent workload with `environment` or `args` (`weft_environment_unsupported`, `weft_args_unsupported`, cloudspec main 393e5a7), because weft had no field for them.
- weft drafted story:workload-environment-and-args (a Service workload's environment text values and arguments). The runtime consumer records this need as its row R113.
- Blocked on weft's story landing; its session sends the merge sha.

## Acceptance

- After the weft pin moves to the revision that takes them, `generate weft` writes a workload's `environment` text values and `args` onto the weft workload in the form weft's schema declares; the refusals `weft_environment_unsupported` and `weft_args_unsupported` are removed for those values.
- An environment value that is a secret reference is still refused for weft by name, unless weft's revision declares a secret form.
- A test generates a weft document from an architecture with environment and args and checks it against weft's own schema or validator at the pinned revision.

## weft validator (weft, 2026-11-28)

- No JSON Schema: the check is the crate `product/cloud/crates/weft-cloudspec` (`Submission`, `Refusal`, `canonical()`, `digest()`), which reads format `cloudspec-weft-submission/1`, both member digests and the binding, offline. weft holds copies of cloudspec's golden submissions against a lock file of cloudspec commit and sha256 per file, compared in its slow lane.
- Field shapes are the vendored blocks cloudspec owns (`5-workloads/workloads.yaml`: `Process.command` list of text, `Process.environment` text to text, `prestart`, `stop`, `restart`, `run_as`). The apply route maps snippet parts to a Job profile and, from slot-node-process on, process parts to a Daemon profile with isolation None; `run_as` is required (422 without it). A number or Boolean environment value is taken as its text.
- Status: workload-environment-and-args in weft#38; slot-node-process on weft's integration branch, next PR after #38. weft sends each main sha.
- When the goldens change, tell weft the cloudspec commit so its lock file moves.
