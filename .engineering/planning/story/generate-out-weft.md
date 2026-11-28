---
format: aep.planning-md/3
id: story:generate-out-weft
kind: story
status: implemented
title: 'Outbound generator: the input weft runs, from a cloudspec architecture'
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:translate-in-helm
- depends_on: story:agent-workload-kind
scope:
- confidence: cited
  path: blocks/11-translation/deployments.yaml
- confidence: cited
  path: crates/cloudspec/src/generate/weft.rs
- confidence: cited
  path: fixtures/weft/
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T08:50:43Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T08:54:08Z", actor: "human:operator", revision: 5}
- {from: "active", to: "implemented", at: "2026-11-28T11:01:50Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: the weft target. weft runs a cloudspec specification itself, so the generator writes what weft takes as input and weft's realization does the rest.

## Context

- A consumer's requirement R85, relayed 2026-11-28: the first break of its chain is that no cloudspec output reaches weft.
- Agreed with the weft runtime on 2026-11-28 (option A, passed on as an architecture decision; reversible until the owner confirms): weft reads cloudspec's documents unchanged and writes no translator. The earlier plan, an interim weft formation document, is dropped.
- The submission `cloudspec-weft-submission/1` is one JSON document: `{format, architecture, binding, coverage, digests: {architecture, binding}}`. The architecture is a `cloudspec-architecture/1` document as the architecture check accepts it, the binding is the binding document, and each digest is the sha256 of the canonical JSON of its member.
- weft takes it by digest: `SubmitDeploymentSource` (`blocks/11-translation/deployments.yaml`) has `kind`, `format_version` and `source_digest`. `SourceKind` gains `Cloudspec`, with format version `cloudspec-weft-submission/1`. The bytes are uploaded to weft first, by weft's own upload route.
- What weft runs today: a workload of package kind `snippet` (one bounded command on the local placement). The coverage refuses by name everything else: other package kinds, a long-lived service, frontend, agent, network rules (an inbound endpoint, egress), a secret at start, and volumes. The list is one table in the crate, so it shrinks as weft grows.

## Scope

- `crates/cloudspec` (a new generator module and its command), `blocks/11-translation/deployments.yaml` (`SourceKind::Cloudspec`), `docs/layers.md`, `fixtures/`.

## Acceptance

- `cloudspec generate weft --from <bundle|architecture> [--binding f] --out <submission.json>` writes the submission and prints its sha256. The same input gives the same bytes.
- From a fixture architecture with one snippet workload, the submission equals a golden file, and coverage maps every part.
- From the workstation fixture, the coverage refuses each service, agent, frontend, network rule, secret and volume by name, with the reason "weft does not run this yet". The exit code follows the Kubernetes generator: the file is written and the refusals are listed.
- `ess specify validate --path blocks --strict-requires` exits 0 with `SourceKind::Cloudspec`.
