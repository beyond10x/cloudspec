---
format: aep.planning-md/3
id: story:translate-in-agenticspec
kind: story
status: implemented
title: Inbound translator of agenticspec-deployment/1 into a cloudspec architecture
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:architecture-format-constructs
- depends_on: story:agent-workload-kind
- informed_by: epic:service-contracts
- depends_on: story:contract-needs
scope:
- confidence: cited
  path: crates/cloudspec/src/
- confidence: cited
  path: fixtures/
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T08:50:43Z", actor: "human:operator", revision: 6}
- {from: "proposed", to: "active", at: "2026-11-28T08:50:43Z", actor: "human:operator", revision: 7}
- {from: "active", to: "implemented", at: "2026-11-30T13:30:42Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: one inbound translator, beside `story:translate-in-helm`. An
agenticspec deployment bundle is a deployment artifact like a Compose file or a rendered chart.

## Context

- Input: `agenticspec-deployment/1`, one YAML file with every member inline, each keyed by its
  digest: architecture, nested architectures, contract, binding, packing, `units`, ingress,
  requirements, agent documents, runtimes by OCI digest, the bundle digest. Each unit names `kind`,
  `parts`, `replicas`, `code`, `claims`, `isolation`, `checks`, `schedule`, `secrets`, `egress`,
  `roles`, `source`. Registered per source kind and format version, as every translator is: a new
  bundle format version gets a translator of its own.
- Mapping: `agent` unit to a workload of kind `agent` (`story:agent-workload-kind`; runtime by
  digest over the agent document) with shape service and the unit's replicas; `job` to a job
  started at run time (needs the role "start jobs in the scope"); `scheduled` to a schedule of a
  job with the trigger's policy as overlap rule; `service` and `core` to a service; `store` to a
  contract need on its kind's contract, with the constraints and floor the bundle declares and no
  binding or engine (`story:contract-needs`, `docs/layers.md` § Contract needs), or a volume claim
  by role; an explicit event channel to a need on `queue`, or on `pubsub` when it fans out;
  `model` to the model package with an
  accelerator claim; `external` to an external dependency with an egress route; a link across units
  to a link with protocol; exports to routes (a certificate when public) or internal exposure;
  `metrics_scrape` to series named by KPI id; secret names to secret grants by name; requirements
  kept with the revision, not enforced. Each object carries its source (`story:source-field`).
- Roles are checked against cloudspec's accepted list (`story:accepted-kinds-and-roles`); a role
  outside it is refused by name. Nothing undeclared is granted.
- What lives inside a unit's package and has no cloudspec construct (routing rules, questions,
  decisions, leases, message and event triggers, spawned sub-agents) stays in the package and is
  listed in the coverage report as mapped with loss.
- Sample inputs: a few deployment bundles written for this translator's tests, committed under
  `fixtures/agenticspec/` with a digest, as `fixtures/helm/` holds a chart. They are inputs of a
  test, not a copy of another repository: no lock on an agenticspec commit, no vendoring tool.

## Scope

- `crates/` (the translator, beside the Helm translator), `fixtures/agenticspec/` (the sample
  bundles, committed with a digest)

## Acceptance

Every sample bundle translates into an architecture the architecture check accepts, with a
coverage report in which every unit, link, export and role is mapped, mapped with loss (the loss
named) or refused by name; every agent unit yields one workload of kind `agent` and none of kind
process; a bundle whose unit names an unknown role is refused with that role named; the same input
gives the same bytes twice; the test step fetches nothing.
