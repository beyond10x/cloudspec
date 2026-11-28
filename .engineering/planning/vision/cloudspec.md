---
format: aep.planning-md/3
id: vision:cloudspec
kind: vision
status: draft
title: 'cloudspec: cloud and infrastructure architectures as specifications'
summary: Layered building blocks, architectures, KPIs, simulation and search, ingestion, ports to a target
revision: 1
---
## Vision

cloudspec is the specification level for infrastructure and cloud architectures, as agenticspec is
for agent sessions: layered building blocks written in ESS, architecture documents composed from
them, KPIs on every block and component, simulation and search, ingestion of a live Kubernetes
cluster into an architecture, and the ports a target must serve to realize one. weft is the first
product built on it (`docs/boundary.md`).

Origin: the owner's request of 2026-11-28 (condensed in `docs/vision.md`).

## Objectives

1. Building blocks: the blocks of a cloud architecture in layers, as the ESS system `cloud`, with
   the blocks weft defines today moved here and weft built on them (`docs/vision.md` 1, 3, 11).
2. KPIs: every block and component has KPIs with a unit and a direction, and one definition
   scores a simulated and an observed run (`docs/vision.md` 2).
3. Architectures and search: an architecture is written, checked, simulated under load and faults,
   and improved by a search over its open choices for a stated use case (`docs/vision.md` 4, 5, 7).
4. Ingestion and remodelling: a live Kubernetes cluster becomes an architecture, which can be
   changed and projected back as changes a target applies (`docs/vision.md` 6, 8).
5. Realization: an architecture and a configuration name the ports a target must serve; adapters
   deploy it to plain Kubernetes, to substrate or to a vendor's managed services (`docs/vision.md` 10).
6. Studio: architectures are explored, evaluated and searched in one app (`docs/vision.md` 9).
