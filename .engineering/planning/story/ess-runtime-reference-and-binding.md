---
format: aep.planning-md/3
id: story:ess-runtime-reference-and-binding
kind: story
status: implemented
title: The reference shows what the ess_runtime contract states, and unknown ess_runtime parts are refused
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T21:43:06Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T21:43:06Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T21:43:06Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A reader of the generated reference sees everything the `ess_runtime` contract states, and a
binding that names an `ess_runtime` part the architecture does not have is refused like any other
unknown part.

Found 2026-11-29 after `story:ess-system-kubernetes-form` and `story:ess-trusted-caller-identity`:
the contract page shows neither `probes` nor `trusted_caller`, and `binding_unknown_part` does not
look at the keys of `ess_runtime`.

## Acceptance

- The generated reference page of a contract shows its `probes` (each probe and its path) and its
  `trusted_caller` (the caller form, required and optional members, the secret, the refusal status
  and the proxy sentence) when the contract declares them; a contract without them shows nothing
  extra.
- `ess_runtime.<name>` in a binding where `<name>` is not a part of the architecture is refused as
  `binding_unknown_part`, with the path of the key; a part that exists but is not an `ess_system`
  part keeps its current refusal.
- A test fails when either field is missing from the page, and a test fails when an unknown
  `ess_runtime` key passes.
