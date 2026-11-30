---
format: aep.planning-md/3
id: epic:runtimes
kind: epic
status: draft
title: 'Runtimes and bindings: which runtime serves which workload port'
relations:
- serves: vision:cloudspec
- informed_by: epic:translation
revision: 7
---
# Runtimes and bindings: which runtime serves which workload port

## Order

The owner, 2026-11-28 (relayed by the agentic operator): a cloudspec architecture translated from
a source holds the ports of its sub-specifications; at deployment those ports are mapped to
runtimes (an agent runtime today, a hosted agent or GPU runtime later); cloudspec models runtimes
as a main domain, and weft aggregates runtimes: abstract formations, run on different runtimes.
About 02:35 CET: "cloudspec should only know agenticspec as a sort of deployment artifact, in the
same way as a Docker Compose is a deployment artifact."

## Two port layers, named apart

- **Workload ports** (upward): what a workload's own specification needs served. A
  sub-specification of any source brings them unchanged with its source named
  (`story:source-field`): an agent workload its session, tool-call and model-call ports, an ESS
  system its commands and views, a model its inference port, a container its exposed ports. A
  runtime serves them.
- **Platform ports** (downward): what a runtime needs from the place it runs on: node layer N1-N7
  and cloud layer C1-C9 (`docs/platform-ports.md` in this repository, moved from weft), served by
  adapters per placement (`epic:realization`).

## Outcome

- **Runtime** (main domain): a runtime declares the roles and workload ports it serves and the
  facts admission needs: isolation levels, egress, secret delivery, capacity, cost, and the
  platform ports it needs. cloudspec names the roles: `agent-runtime` (an agent runtime),
  `ess-runtime` (an ESS runtime), `model-runtime` (a model server), `process-runtime`
  (a runtime that serves the `exec` and `workloads` ports).
- **Binding**: per deployment, each role or workload port is mapped to one runtime. The same
  architecture deploys to another runtime by changing only the binding.
- **Admission**: a workload port no bound runtime serves, or a platform port the placement does
  not serve for the chosen runtime, is reported before anything starts (Admitted(plan) or
  Refused(missing[])).
- weft holds several runtimes and places each workload on the runtime its binding names; a
  runtime may also run outside weft (a hosted service), reached through connectors.

## Scope

- The domains Runtime, Binding and the admit report, in cloudspec's building blocks.
- Contract needs (`docs/layers.md` § 1, § Contract needs): a runtime declares the engines it can
  bind per contract, a binding maps each need to one, and admission refuses an unbound need, a
  refused engine and a guarantee below the floor, each by name
  (`story:admission-contract-needs`).
- Workload ports (`docs/layers.md` § 5 Workload ports): a binding picks the transport of each
  session port and the listener of each public channel, and admission refuses an unresolved use,
  a session port without a channel and a contract not on the accepted list, each by name
  (`story:port-resolution-check`).
- The runtime catalogue entries for an agent runtime, an ESS runtime, a model server and a process runtime.
- Out of scope: building a runtime; the platform ports themselves (`epic:realization`).

## Acceptance

- The example architecture with an agent workload and an ESS-system workload admits with a binding
  of role `agent-runtime` to an agent runtime and `ess-runtime` to an ESS runtime, and is refused, naming the
  unserved workload ports, with a binding to a runtime that lacks them.
- Changing only the binding changes the runtime of every agent workload; the architecture
  document's digest is unchanged.
- Admission reads the architecture and the binding only: the admit report of one architecture is
  the same whether it was written by hand or translated from any source.
