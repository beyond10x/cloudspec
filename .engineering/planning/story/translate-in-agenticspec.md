---
format: aep.planning-md/3
id: story:translate-in-agenticspec
kind: story
status: draft
title: Inbound translator of agenticspec-deployment/1 into a cloudspec architecture (C2)
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:architecture-format-constructs
- depends_on: story:agenticspec-fixture-bundles
- depends_on: story:agent-workload-kind
revision: 1
---
## Epic

Decomposes `epic:translation`, first inbound translator; agenticspec request C2 (agenticspec
`design/deployment.md`, branch `design/ingress` at `a47e0c9`, § Requests to cloudspec and K13).

## Context

- Input: `agenticspec-deployment/1`, one YAML file with every member inline, each keyed by its
  digest: architecture, nested architectures, contract, binding, packing, `units`, ingress,
  requirements, agent documents, runtimes by OCI digest, the bundle digest (design K6). Each unit
  names `kind`, `parts`, `replicas`, `code`, `claims`, `isolation`, `checks`, `schedule`, `secrets`,
  `egress`, `roles`, `source` (K7).
- Mapping (K13): `agent` unit to a component with the agent package (runtime by digest over the
  agent document) and shape service with the unit's replicas; `job` to a job started at run time
  (needs the role "start jobs in the scope"); `scheduled` to a schedule of a job with the trigger's
  policy as overlap rule; `service` and `core` to a service; `store` to a managed-service binding
  or a volume claim by role; `model` to the model package with an accelerator claim; `external` to
  an egress link to a named destination; a link across units to a link with protocol; exports to
  routes (a certificate when public) or internal exposure; `metrics_scrape` to series named by KPI
  id; secret names to secret grants by name; requirements kept with the revision, not enforced.
- Role binding reported per role in the coverage report; a role the target cannot serve is refused
  by name. Nothing undeclared is granted.
- Not mapped (served inside the `core` unit, checked by agenticspec): routing invariants beyond the
  allow-list, questions, decisions, leases, `on_message` and `on_event` triggers, spawned
  sub-agents.

## Scope

- `crates/` (the translator, proposed `cloudspec-translate`), `blocks/` (the translator's
  registration as a row), tests on the fixtures of `story:agenticspec-fixture-bundles`

## Acceptance

Every vendored fixture bundle translates into an architecture the architecture check accepts, with
a coverage report in which every unit, link, export and role is mapped, mapped with loss or refused
by name; a bundle whose unit names an unknown role is refused with that role named; the same bundle
and translator version give the same bytes twice.
