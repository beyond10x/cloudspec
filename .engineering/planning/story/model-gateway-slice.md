---
format: aep.planning-md/3
id: story:model-gateway-slice
kind: story
status: implemented
title: An LLM gateway with a credential pool is composed and provides model_endpoint
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T02:43:52Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T02:43:52Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T02:43:52Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

An LLM gateway with a credential pool is composed from cloudspec parts, the slice as a whole
provides `model_endpoint`, and the architecture is ready to run on a runtime: `cloudspec ports`
names every port it needs and `cloudspec generate weft` writes its submission or refuses by name.

## Acceptance

- A group may provide a contract on behalf of its parts: `provides: [{contract, via: <part>.<port>}]`
  on a group; a link to the group reaches that port; the check refuses a `via` that names no in port
  of a part of the group, or one whose contract differs (named rules, one broken example each).
  Callers of the group see one `model_endpoint` and nothing of its inside.
- The credential pool (story:credential-pool), in the parts it needs here: the pool is a part of
  kind `ess_system` whose system is the pool's ESS specification (members as secret references,
  selection by an ordered related head); its members are secrets by name, never values.
- The gateway is a `service` part that provides `model_endpoint` and has one outgoing
  `model_endpoint` need per upstream; its routes (model name to upstream need, with a mapping of the
  model name the upstream expects) are typed configuration declared in the format table, refused by
  name when a route names no upstream.
- An example architecture `architectures/model-gateway.yaml`: a caller outside, a group `llm` that
  provides `model_endpoint` via the gateway, the gateway calling the pool for the member and one
  upstream provider as an external part. No image, binary or product is named; programs come from
  the deployment binding, which is not in this repository.
- `cloudspec check` passes it, `cloudspec render html` draws it on the site, `cloudspec ports` lists
  its ports, and `cloudspec generate weft` either writes the submission or names every refusal; the
  list of ports weft does not serve yet is in the report.
