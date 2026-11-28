---
format: aep.planning-md/3
id: story:port-resolution-check
kind: story
status: active
title: 'Port resolution: every use resolves to a provider, every session port has a channel, every needed contract is accepted, each refused by name'
relations:
- decomposes: epic:runtimes
- serves: vision:cloudspec
- depends_on: story:workload-ports
- informed_by: story:accepted-kinds-and-roles
- informed_by: story:admission-contract-needs
scope:
- confidence: inferred
  path: architectures
- confidence: inferred
  path: blocks/10-runtimes/binding.yaml
- confidence: inferred
  path: blocks/10-runtimes/runtime.yaml
- confidence: inferred
  path: crates
- confidence: inferred
  path: translation/accepts.yaml
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T20:40:51Z", actor: "human:operator", revision: 4}
- {from: "proposed", to: "active", at: "2026-11-28T20:40:51Z", actor: "human:operator", revision: 5}
---
## Epic

Decomposes `epic:runtimes`: admission of workload ports. Every required port of a deployment
resolves to a provider, a transport or an accepted contract, or the deployment is refused before
anything starts, each missing item by name.

## Context

- Design: `docs/layers.md` § 5 Workload ports, § Rules, each refused by name. The ports and the
  link fields `from_port` and `to_port`: `story:workload-ports`.
- The rules a consumer (the planning of a multi-tenant product) asked to have checked: every use
  resolves to a provider; every session port has a channel offering its contract; every
  managed-service kind is on the accepted list. A transport is chosen per deployment, never by the
  workload.
- The refusals:
  - `use_unresolved` (checker and admission): a required `use` or `usage` port with no link to an
    in port of a provider in the same architecture, or a link whose ports differ in contract or
    major version; names the part, the port, the contract and version.
  - `session_without_channel` (admission): a required `session` port for which the binding picks
    no transport, or one that does not offer the port's contract or lacks a control command or
    codec it needs (`docs/layers.md` § 0 Media sessions); names the part, the port, the contract,
    and the transport with what it lacks.
  - `contract_not_accepted` (checker and admission): a `need` port whose contract is not on the
    published list of accepted contracts; names the part, the port and the contract.
  - `public_channel_off_edge` (checker): a `public_channel` port on a part not on the border.
  - `certificate_missing` (admission): a public `public_channel` endpoint with no entry-point
    certificate.
- The accepted list is the published vocabulary of `story:accepted-kinds-and-roles`
  (`translation/accepts.yaml`, generated). Its refusal names follow that list; the list gains the
  accepted contracts, generated from the contract blocks of layer 1.
- The admit report is the one `epic:runtimes` names: `Admitted(plan)` or `Refused(missing[])`,
  beside the refusals of `story:admission-contract-needs`. An optional port is never refused; the
  plan lists it as unbound.

## Scope

- `blocks/10-runtimes/binding.yaml`: the binding entry of a session port (port to transport) and
  of a public channel (port to listener), and the refusals above;
  `blocks/10-runtimes/runtime.yaml`: the transports a runtime serves per session block. These are
  the workload-port parts of the Runtime and Binding domains; the contract-need parts are
  `story:admission-contract-needs` (same two files; the stories merge one after another).
- The checker (`crates/cloudspec`): `use_unresolved`, `contract_not_accepted`,
  `public_channel_off_edge`, each with one broken architecture under `architectures/broken/`.
- Admission in `crates/`: all five refusals, one refused example each under `architectures/`.
- The `contracts` entry of the generated accepted list, in its generator (shared with
  `story:accepted-kinds-and-roles`; merges after it).

## Acceptance

Given an example architecture with a workload `agent` declaring an in `session` port `call` on
`media_session/1` (handling `hang_up` and `transfer`), an out `use` port `stt` on a streaming
speech-to-text contract `speech_to_text/1`, and an out `need` port `log` on `stream`; a workload
`stt-engine` with an in `session` port on `speech_to_text/1`; a link from `agent` (`from_port:
stt`) to `stt-engine`; and a runtime that serves `media_session` over `media_bridge` and over `sip` + `rtp`:

- a binding of `call` to `media_bridge` admits, with a plan that names the transport of `call`,
  the provider of `stt` and the engine of `log`; a binding of `call` to `sip` + `rtp` admits too,
  and the architecture document's digest is the same in both;
- without the link, `cloudspec check --json` gives `"valid": false` with one violation
  `use_unresolved` whose subject is `agent` and whose message names the port `stt` and its
  contract and version; with the link but the provider's port on another major version, the same
  violation;
- a binding of `call` to a transport without `transfer` is refused with `session_without_channel`
  naming `agent`, `call`, `media_session/1`, the transport and `transfer`; a binding with no entry
  for `call` is refused with the same name;
- a `need` port on a contract absent from the accepted list is refused with
  `contract_not_accepted` naming the part, the port and the contract, by the checker and by
  admission;
- the same `stt` port marked optional, without the link, admits with `stt` listed as unbound;
- one broken or refused example each for `public_channel_off_edge` and `certificate_missing`
  gives that refusal alone.

The test step stays within 60 s per test and 120 s for the step; a pool job over 10 minutes is
killed.

## Consumer request (2026-11-28)

A catalogue-translating consumer (request C1) checks these rules in its own code until `cloudspec check` runs them: `use_unresolved`, `public_channel_off_edge` and `contract_not_accepted` are this story's for the checker (`session_without_channel` and `certificate_missing` stay with admission and story:check-binding); each is in RULES, has a broken fixture, and is reported by `check --json` under the name docs/layers.md gives it.
