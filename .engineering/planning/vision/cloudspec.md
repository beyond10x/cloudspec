---
format: aep.planning-md/3
id: vision:cloudspec
kind: vision
status: draft
title: 'cloudspec: cloud and infrastructure architectures as specifications'
summary: Layered building blocks, architectures, KPIs, simulation and search, ingestion, ports to a target
revision: 4
---
## Vision

cloudspec is the specification level for infrastructure and cloud architectures, and their
intermediate representation, as codespec is for code: layered building blocks written in ESS,
architecture documents composed from them, KPIs on every block and component, translation of every
source into cloudspec and generation of every target out of it, an in-memory runtime, simulation
and search, ingestion of a live Kubernetes cluster into an architecture, and the ports a runtime
must serve to realize one. An agent is a workload kind of cloudspec's own. A source is a deployment
artifact read by an inbound translator: a Docker Compose file, a Helm chart, Kubernetes manifests,
an ESS system, an agenticspec deployment bundle; cloudspec knows each only as such.

weft is the runtime that realizes a cloudspec specification on a placement through ports and
adapters; the enterprise multi-tenant cloud is one example specification weft runs, and its product
layers are that example's (`docs/boundary.md` § Roles).

Origin: the owner's request of 2026-11-28 (condensed in `docs/vision.md`). The owner, 2026-11-28
about 02:08 CET: "weft is the runtime for a cloudspec. In weft there is one use case of that, one
example: the enterprise multi-tenant cloud." About 02:14 CET (decision D5): cloudspec is the lowest
common point, the intermediate representation; every source translates into it, every target is
generated out of it. About 02:17 CET: "what must not be missing is an in-memory runtime, which is
also the thing we typically would use for the simulations." About 02:35 CET: "cloudspec should only
know agenticspec as a sort of deployment artifact, in the same way as a Docker Compose is a
deployment artifact."

## Objectives

1. Building blocks: the blocks of a cloud architecture in layers, as the ESS system `cloud`, with
   the blocks weft defines today moved here and weft built on them (`docs/vision.md` 1, 3, 11).
2. KPIs: every block and component has KPIs with a unit and a direction, and one definition
   scores a simulated and an observed run (`docs/vision.md` 2).
3. Architectures and search: an architecture is written, checked, simulated under load and faults,
   and improved by a search over its open choices for a stated use case (`docs/vision.md` 4, 5, 7).
4. Ingestion and remodelling: a live Kubernetes cluster becomes an architecture, which can be
   changed and projected back as changes a target applies (`docs/vision.md` 6, 8).
5. Realization: an architecture and a configuration name the ports a runtime must serve; weft's
   adapters realize it on a placement, a runtime serves the node layer (`docs/vision.md` 10).
6. Studio: architectures are explored, evaluated and searched in one app (`docs/vision.md` 9).
7. Translation: every source translates into cloudspec and every target is generated out of it,
   and a translation counts only when source and target pass the same check (`docs/vision.md` 12,
   14).
8. In-memory runtime: any architecture runs in one process, deterministic under a seed, as the
   engine of simulation and search, the reference of the equivalence check and the studio's
   backend (`docs/vision.md` 13).
