---
format: aep.planning-md/3
id: epic:translation
kind: epic
status: draft
title: 'Translation: every source into cloudspec, every target out of it, checked by an equivalence harness'
relations:
- serves: vision:cloudspec
- depends_on: epic:building-blocks
- depends_on: epic:memory-runtime
revision: 3
---
## Order

The owner, 2026-11-28 about 02:14 CET (decision D5): cloudspec is the lowest common point, the
intermediate representation. Every source translates into cloudspec, every target is generated out
of it; weft runs only cloudspec specifications. His example: a Helm chart to cloudspec to a
deployment plan for another orchestrator, "like converting JavaScript to C with codespec". About
02:35 CET: "cloudspec should only know agenticspec as a sort of deployment artifact, in the same
way as a Docker Compose is a deployment artifact."

## Outcome

cloudspec translates sources into cloudspec specifications and generates targets from them, and a
translation counts only when source and target pass the same check. Serves `vision:cloudspec`
objective 7.

- Inbound translators (source to cloudspec), each a deployment artifact read the same way: Helm
  chart; Kubernetes manifests; a live cluster (through ESS's `ess import kubernetes` infra
  observation, `epic:ingestion`); Docker Compose; an ESS system; an agenticspec deployment bundle
  (`agenticspec-deployment/1`).
- Outbound generators (cloudspec to target): Kubernetes manifests; Helm; Nomad job; Amazon ECS task
  definitions; Docker Compose; systemd units; Terraform; `memory` (`epic:memory-runtime`); weft,
  which runs the specification itself.

## The format every source lands in

The format is cloudspec's own and the same for every source; no translator adds constructs for its
source.

- The constructs of a deployable architecture (`story:architecture-format-constructs`), with the
  workload kind `agent` (`story:agent-workload-kind`).
- Provenance of every object from any source: source format, digest, object path
  (`story:source-field`).
- The published list of accepted workload kinds, shapes and roles, and per translator the source
  kinds and refusal names (`story:accepted-kinds-and-roles`).
- The observation contract a runtime reports (`story:observation-contract`).
- External dependencies with egress routes, and KPI ids qualified by system
  (`story:external-dependencies-and-kpi-ids`).

## Rules of every translation

- From weft's translator model, which moves here with `deployments` (`docs/boundary.md` row 19;
  `weft:docs/domain-sketch.md:354-366`): registered per source kind and format version;
  deterministic (source digest and translator version give the same bytes); a coverage report with
  every object mapped, mapped with loss (what was dropped) or refused by name; a refused object
  stops a deploy; no grant beyond what the source declares.
- Each translator's tests read sample inputs committed with a digest under `fixtures/<source>/`;
  no lock on another repository's commit.
- After codespec (`codespec:README.md`: source to `cir/1` to source; a translation counts when the
  original and every output print the same bytes on the same seeded inputs; what a reader cannot
  express is kept verbatim as a `foreign` statement and listed as a refusal):
  - a translation counts only when the source and the generated target pass the same check, the
    equivalence harness (`story:equivalence-harness`): the same simulation on the in-memory runtime
    (same seeded load, the same KPI results within stated tolerances) and the same structural facts
    (entry points, links, grants, claims);
  - what a reader cannot express is kept verbatim as a `foreign` element of the specification and
    listed as a refusal in the coverage report.
- Prior art, Kubernetes only: ESS's path `infra-observation/1` to `infra-ir/1` to
  `ess generate project kubernetes` (ESS's local cluster example, README line 3, `:13`, `:137`).

## Scope

- The translation records (`Translator`, `DeploymentSource`, `Translation`, `CoverageEntry`) in
  `blocks/` with `deployments`, plus the `foreign` element and its refusal.
- The format constructs of § The format every source lands in.
- First inbound translators: Helm (`story:translate-in-helm`) and `agenticspec-deployment/1`
  (`story:translate-in-agenticspec`). First outbound generators: Kubernetes manifests and weft. The
  others are named here and planned later.
- The equivalence harness.

Not in scope: the live-cluster reader itself (`epic:ingestion`, which follows these rules); the
in-memory runtime (`epic:memory-runtime`); weft's adapters; how any source tool draws or renders
what it wrote.

## Acceptance

- The sample inputs of each first inbound translator (a Helm chart, an agenticspec deployment
  bundle) translate into a cloudspec architecture with full coverage (every object mapped, mapped
  with loss or refused by name); the same input and translator version give the same bytes twice.
- From one of those architectures, the Kubernetes generator writes manifests, and the equivalence
  harness passes on the source and the generated target; a mutated target (one link removed)
  fails it.
- An unknown object in a fixture appears as a `foreign` element and a refusal in the coverage
  report.
- The test step reads committed fixtures only, makes no network request, and stays within 60 s per
  test and 120 s for the step.
