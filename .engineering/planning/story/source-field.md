---
format: aep.planning-md/3
id: story:source-field
kind: story
status: draft
title: A source field on every object, kept into target objects and observations (C3)
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:translate-in-agenticspec
- depends_on: story:generate-out-kubernetes
revision: 1
---
## Epic

Decomposes `epic:translation`; agenticspec request C3 (agenticspec `design/deployment.md`, branch
`design/ingress` at `a47e0c9`, § Requests to cloudspec; the `source` field of K7, what comes back in
K15).

## Context

A runtime's observation maps to no unit or part unless the source survives translation and
realization (design § Risks). The source is the source document's digest and format and the object
path in it (for a bundle: bundle digest, unit name, part paths).

## Scope

- `blocks/` (a `source` value type on every architecture object and on every observation), the
  translators and generators of `epic:translation` (carry it), the observation contract
  (`story:observation-contract`)

## Acceptance

After translating a fixture bundle and generating Kubernetes manifests from the result, every
object of the architecture and every generated manifest carries the source of the unit it came from
(an annotation in the manifests), and the coverage test fails when one object lacks it.
