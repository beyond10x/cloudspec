---
format: aep.planning-md/3
id: story:weft-environment-and-args
kind: story
status: draft
title: generate weft maps environment text values and args once weft takes them
relations:
- decomposes: epic:realization
- serves: vision:cloudspec
revision: 1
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
