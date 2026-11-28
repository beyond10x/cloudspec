---
format: aep.planning-md/3
id: epic:service-contracts
kind: epic
status: draft
title: 'Service contracts: layer 1, managed services as operations, guarantees and KPIs'
summary: record, key-value, artifact, semantic and graph stores, a container registry, a queue, pub/sub, a SIP registrar and outbound proxy; contract needs with engine constraints and a guarantee floor; agenticspec store kinds map onto them; the checker metaspec reads
relations:
- serves: vision:cloudspec
- depends_on: epic:protocols
revision: 6
---
## Order

The owner, 2026-11-28 about 03:00 CET (dictated): cloudspec should also define managed services,
among them a SIP registrar, a SIP outbound proxy, a relational record store, a key-value store, a
queue and a semantic store: contracts, whereas the SIP stuff is protocol stuff.

## Outcome

Layer 1 of the ESS system `cloud` exists in `blocks/1-contracts/`: one contract per managed
service, `record_store`, `key_value_store`, `artifact_store`, `container_registry`,
`semantic_store`, `graph_store`, `queue`, `pubsub`, `stream`, `model_endpoint`, `sip_registrar`,
`sip_outbound_proxy`. Each declares its operations (commands, events, refusals by name), its
guarantees (durability, ordering, consistency, delivery, expiry as declared settings, their values
weakest first) and its KPIs (rows
of `kpis/catalogue.yaml`). A part that needs a managed service holds a contract need
(`contract_need`): the contract, engines required or refused by name, and a guarantee floor; no
engine until a binding picks one (the owner's rule of 2026-11-28 about 03:33 CET, relayed). One
store contract serves every source: agenticspec's store kinds `record`, `artifact`, `key_value`,
`semantic`, `graph` map onto them one to one, and its event channel onto `queue`, or `pubsub` when
it fans out (decision D6, default A: cloudspec owns the contracts). An architecture composed from
these blocks is checked by `cloudspec check --json`, which metaspec reads. Serves objectives 1 and
2 of `vision:cloudspec`. Design: `docs/layers.md` § 1, § Layout.

## Scope

- The twelve contract blocks (`artifact_store` comes with `story:blocks-skeleton`; one story each
  for the others: `story:contract-pubsub`, `story:contract-container-registry` and the
  `story:contract-*` stories before them, `story:contract-stream`,
  `story:contract-model-endpoint`; `graph_store` follows as a story of this epic).
- Contract needs: the block `contract_need` and its check in the architecture
  (`story:contract-needs`).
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

- `ess specify validate --path blocks --strict-requires` exits 0 with the twelve contract blocks and
  `contract_need`; `ess specify compile --path blocks --format json` lists each with the
  operations and events `docs/layers.md` § 1 names for it.
- Every contract has at least a throughput, a latency and a failure-rate KPI in
  `kpis/catalogue.yaml`, and the catalogue check exits 0.
- An example architecture with one need of each contract gives `"valid": true` from
  `cloudspec check --json`, and each `architectures/broken/<rule_id>.yaml` gives `"valid": false`
  with violations of that one rule only.
- `docs/layers.md` maps each of agenticspec's five store kinds to exactly one contract, and each
  event channel to exactly one of `queue` and `pubsub` by whether it fans out.

## Ambiguities

- D6 (who owns the store contracts): requires-stakeholder-input; default A in `docs/layers.md`.
- A log with replay is the contract `stream` of its own, not a mode of `queue`: a read neither
  removes a record nor delivers it once per subscriber (`docs/layers.md` § Stream and model
  endpoint; a consumer asked for it beside `model_endpoint`).
- The durability levels (`none`, `instance`, `zone`, `region`): inferable from the placements of
  layer 2.
