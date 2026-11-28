---
format: aep.planning-md/3
id: epic:service-contracts
kind: epic
status: draft
title: 'Service contracts: layer 1, managed services as operations, guarantees and KPIs'
summary: record, key-value, artifact, semantic and graph stores, a queue, a SIP registrar and outbound proxy; agenticspec store kinds map onto them; the checker metaspec reads
relations:
- serves: vision:cloudspec
- depends_on: epic:protocols
revision: 1
---
## Order

The owner, 2026-11-28 about 03:00 CET (dictated): cloudspec should also define managed services,
among them a SIP registrar, a SIP outbound proxy, a relational record store, a key-value store, a
queue and a semantic store: contracts, whereas the SIP stuff is protocol stuff.

## Outcome

Layer 1 of the ESS system `cloud` exists in `blocks/1-contracts/`: one contract per managed
service, `record_store`, `key_value_store`, `artifact_store`, `semantic_store`, `graph_store`,
`queue`, `sip_registrar`, `sip_outbound_proxy`. Each declares its operations (commands, events,
refusals by name), its guarantees (durability, ordering, consistency, delivery, expiry as declared
settings) and its KPIs (rows of `kpis/catalogue.yaml`). One store contract serves every source:
agenticspec's store kinds `record`, `artifact`, `key_value`, `semantic`, `graph` and its event
channel map onto them one to one (decision D6, default A: cloudspec owns the contracts). An
architecture composed from these blocks is checked by `cloudspec check --json`, which metaspec
reads. Serves objectives 1 and 2 of `vision:cloudspec`. Design: `docs/layers.md` § 1, § Layout.

## Scope

- The eight contract blocks (`artifact_store` comes with `story:blocks-skeleton`; one story each
  for the others; `graph_store` follows as a story of this epic).
- `kpis/catalogue.yaml` with the KPIs of every contract and a check of its fields
  (`story:kpis-catalogue`).
- The composed-document format `cloudspec-architecture/1` (`parts`, `links`, `border`, `in`,
  `per`), the checker with its JSON report and one broken architecture per rule
  (`story:checker-json`).
- D6 written in `docs/layers.md` with its default and the mapping tables.

## Out of Scope

- Managed service instances, offerings and backups (layer 8 `services`): `epic:building-blocks`.
- Which product or runtime plays a contract: a binding (`epic:runtimes`).
- The agenticspec translator that applies the mapping (`story:translate-in-agenticspec`).
- Behavioural models of a contract (`epic:memory-runtime`) and computing a KPI from events
  (`epic:kpis`).
- Every architecture construct beyond the skeleton (`story:architecture-format-constructs`).

## Acceptance

- `ess specify validate --path blocks --strict-requires` exits 0 with the eight contract blocks;
  `ess specify compile --path blocks --format json` lists each with the operations and events
  `docs/layers.md` § 1 names for it.
- Every contract has at least a throughput, a latency and a failure-rate KPI in
  `kpis/catalogue.yaml`, and the catalogue check exits 0.
- An example architecture with one part of each contract gives `"valid": true` from
  `cloudspec check --json`, and each `architectures/broken/<rule_id>.yaml` gives `"valid": false`
  with violations of that one rule only.
- `docs/layers.md` maps each of agenticspec's five store kinds and its event channel to exactly one
  contract.

## Ambiguities

- D6 (who owns the store contracts): requires-stakeholder-input; default A in `docs/layers.md`.
- Whether a log with replay (a stream) is a mode of `queue` or a contract of its own:
  requires-stakeholder-input.
- The durability levels (`none`, `instance`, `zone`, `region`): inferable from the placements of
  layer 2.
