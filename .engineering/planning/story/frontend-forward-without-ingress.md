---
format: aep.planning-md/3
id: story:frontend-forward-without-ingress
kind: story
status: implemented
title: A frontend's forwards work, or are refused by name, on a cluster without an ingress controller
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T13:30:40Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T13:30:40Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T13:30:40Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A frontend whose UI unit has an `upstream` gets a working route on a Kubernetes cluster that runs
no ingress controller, or the generator and the manifest check say by name that it does not, so a
deploy never ends with a frontend whose forwarded path answers nothing.

Reported 2026-11-30 by an adopter deploying to a local cluster: the forward of a UI unit's
`upstream` is written only as an Ingress path, the cluster serves no Ingress, and `check
kubernetes` passes.

## Acceptance

- The binding states how the cluster serves Ingress objects (proposal: `target.ingress:
  {class: <name>}` or `target.ingress: none`); a binding that says nothing keeps today's output.
  With a class, every Ingress carries `ingressClassName`.
- With `target.ingress: none`, `generate kubernetes` writes no Ingress; a frontend with forwards
  is served through its own Service, and its static server forwards each `forward` path to the
  upstream unit's Service when the binding marks that server as able to forward; otherwise the
  frontend is refused by name (proposal: `forward_needs_ingress`), naming the forward.
- `check kubernetes --binding` refuses an Ingress in the directory when the binding says the
  cluster serves none (proposal: `ingress_not_served`), and a frontend forward that reaches
  nothing.
- A golden of a frontend with an upstream under `target.ingress: none`; `docs/cli.md` and the
  local deploy docs say what to write in the binding for a cluster without an ingress controller.
- No product name of an ingress controller, server or cluster tool appears in the repository.
