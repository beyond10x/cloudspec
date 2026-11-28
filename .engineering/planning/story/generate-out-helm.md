---
format: aep.planning-md/3
id: story:generate-out-helm
kind: story
status: draft
title: 'Outbound generator: a Helm chart from a cloudspec architecture, one namespace per scope'
summary: Helm chart with each scope as a namespace; unbound contract needs listed, never turned into engines
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:generate-out-kubernetes
- depends_on: story:architecture-format-constructs
- depends_on: story:contract-needs
revision: 2
---
## Epic

Decomposes `epic:translation`: the Helm outbound generator, after the plain Kubernetes one.

## Context

- The owner, 2026-11-28 about 03:49 CET (relayed): a runtime's own deployment is a cloudspec
  architecture turned into its target by cloudspec's generators, for example a Helm chart with three
  namespaces (operator and control plane, user space, shared services).
- Each scope (layer 3) of the architecture becomes one namespace; a part lands in its scope's
  namespace. A contract need stays unbound in the chart unless a binding is given; an unbound need
  is listed in the coverage report by name, never turned into an engine
  (`docs/layers.md` § Contract needs).
- Shares the object mapping of `story:generate-out-kubernetes`; adds the chart layout, values for
  what a search or an operator may vary (`{value, vary}`), and the namespaces.

## Scope

- `crates/` (the generator), golden charts under `fixtures/`

## Acceptance

From the self-architecture example of `story:architecture-format-constructs` (three scopes), the
generator writes a chart equal to a committed golden chart with three namespaces, each part in its
scope's namespace; `helm template` of the chart gives the same objects as
`story:generate-out-kubernetes` for the same architecture; every construct with no Helm form and
every unbound contract need is named in the coverage report.
