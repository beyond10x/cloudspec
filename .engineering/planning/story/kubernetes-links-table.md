---
format: aep.planning-md/3
id: story:kubernetes-links-table
kind: story
status: draft
title: Links found by data rules in translate kubernetes
relations:
- decomposes: epic:ingestion
- serves: vision:cloudspec
- depends_on: story:kubernetes-kinds-table
revision: 3
---
## Epic

Decomposes `epic:ingestion`: `translate kubernetes` finds the links between workloads and to their needs from generic Kubernetes rules held as data.

## Context

- A production-stack consumer, 2026-11-28: its translated architecture has 67 parts and 83 links; most links were added by a script of its own that reads env values, secret references and the objects that write connection secrets. The rules are generic Kubernetes; only naming conventions are site-specific.
- Its proposal L1-L4, agreed. Its script's rule table and per-rule link counts are the fixture input.
- Rides on `story:kubernetes-kinds-table` (L2 extends that table) and on `provides` from `story:contract-documents` (L4).

## Acceptance

- L1: a data table `translation/kubernetes-links.yaml` beside the kinds table, each rule `{id, source field, target lookup, link {carries, to}}`:
  - env `value`, args, command and mounted ConfigMap text: a host that resolves to a Service (`<svc>`, `<svc>.<ns>`, `<svc>.<ns>.svc[.cluster.local]`, inside a URL or `host:port`) links to the workload the Service selects; the scheme or port gives `carries` (relational, key-value and messaging engine protocols, amqp, http(s), sip);
  - `valueFrom.secretKeyRef`, `envFrom` and a mounted Secret: the object that writes that Secret links the reader to the need it stands for (record_store, queue, key_value_store), and the need to its service instance;
  - a host outside the cluster becomes a layer-13 actor with `external: true`, or the service instance of a managed endpoint.
- Each link carries its evidence (object, field, rule id) into the coverage; a reference no rule resolves is listed in the coverage, never dropped.
- L2: an object kind that writes connection secrets is a row of the kinds table with `produces_secret: {name_field, kind_of_need}`; a new operator is a table row, not code.
- L3: `translate kubernetes --links <file>` reads site rules in the same shape (env name patterns, a custom URL form, a Service alias); the format table checks the file; a site rule never overrides a table rule silently (both are listed when they disagree).
- L4: when a part `provides` the contract a need names, the link goes to the need, so a self-hosted store and a managed one give the same links.
- A neutral fixture built from the consumer's rule table and counts (no names of its stack) gives the same link count per rule as the consumer's script.

## Prototype result (consumer, 2026-11-28, at 9aa52c3)

- 209 links (83 before), 110 parts, `cloudspec check` valid; site rules against generic rules: 0 conflicts.
- Per rule, links / unresolved: service-address 100 / 25 (Services in other namespaces or not rendered); database-user-secret 38; need-provider 24 / 0; external-host 11; service-instance-secret 0; networkpolicy-peer 0; secret-producer 0 / 114 (all from an encrypted source, no producer object rendered); site own-domain 35; site server-alias 1.
- Sources (a link can have several): env value 141, secretKeyRef 38, object references 25, ConfigMap file 6. Carries: http 53, https 34, record_store 63, tcp 47, a messaging engine protocol 8, sip 2, a key-value engine protocol 1, ws 1.
- These counts are the expected numbers of the neutral fixture.

## Added to the acceptance

- Two generic lists in the table: `private_tlds` (internal, local, and the like: a host under one is listed unresolved, never an external actor) and `not_addresses` (true, false, udp, tcp, and the like: never read as a host). An env key matches a pattern only on whole words between underscores.
- A secret from an encrypted source has no producer in the input: it resolves only through a site hint naming its target (L3), otherwise it is listed unresolved with that reason.
- A host that equals an endpoint field of a service-instance object (read from the object's status when the input carries status, as a live cluster read does) links to that service instance, not to an external actor. A rendered input without status lists such a host as `external` with the reason `no status in input`; a site hint may name the instance.
