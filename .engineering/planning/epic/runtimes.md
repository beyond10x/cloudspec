---
format: aep.planning-md/3
id: epic:runtimes
kind: epic
status: draft
title: 'Runtimes and bindings: which runtime serves which workload port'
relations:
- serves: vision:cloudspec
- informed_by: epic:translation
revision: 1
---
# Runtimes and bindings: which runtime serves which workload port

## Order

The owner, 2026-11-28 (relayed by the agentic operator): a cloudspec architecture produced from an
agenticspec specification holds the ports of its sub-specifications; at deployment those ports
are mapped to runtimes (Loom for agents today, a hosted agent or GPU runtime later); cloudspec
models runtimes as a main domain, and weft aggregates runtimes: abstract formations, run on
different runtimes.

## Two port layers, named apart

- **Workload ports** (upward): what a workload's own specification needs served. A
  sub-specification brings them unchanged with its source named: an agenticspec agent unit its
  contract ports (session, tool call, model call), an ESS system its commands and views, a model
  its inference port. A runtime serves them.
- **Platform ports** (downward): what a runtime needs from the place it runs on: node layer N1-N7
  and cloud layer C1-C9 (weft `docs/platform-ports.md`), served by adapters per placement
  (`epic:realization`).

## Outcome

- **Runtime** (main domain): a runtime declares the roles and workload ports it serves (role
  `agent-runtime`: Loom; role `ess-runtime`: Spindle; role `model-runtime`: a model server;
  role `process-runtime`: substrate through weft's exec and workloads ports) and the facts
  admission needs: isolation levels, egress, secret delivery, capacity, cost, and the platform
  ports it needs.
- **Binding**: per deployment, each role or workload port is mapped to one runtime. The same
  architecture deploys to another runtime by changing only the binding.
- **Admission**: a workload port no bound runtime serves, or a platform port the placement does
  not serve for the chosen runtime, is reported before anything starts (Admitted(plan) or
  Refused(missing[])).
- weft holds several runtimes and places each unit on the runtime its binding names; a runtime
  may also run outside weft (a hosted service), reached through connectors.

## Scope

- The domains Runtime, Binding and the admit report, in cloudspec's building blocks.
- The runtime catalogue entries for Loom, Spindle, a model server and substrate processes.
- Out of scope: building a runtime; the platform ports themselves (`epic:realization`).

## Acceptance

- One agenticspec fixture architecture admits with a binding of role `agent-runtime` to Loom and
  is refused, naming the unserved workload ports, with a binding to a runtime that lacks them.
- Changing only the binding changes the runtime of every agent unit; the architecture document's
  digest is unchanged.
