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
revision: 1
---
## Epic

Decomposes `epic:ingestion`: `translate kubernetes` finds the links between workloads and to their needs from generic Kubernetes rules held as data.

## Context

- A production-stack consumer, 2026-11-28: its translated architecture has 67 parts and 83 links; most links were added by a script of its own that reads env values, secret references and the objects that write connection secrets. The rules are generic Kubernetes; only naming conventions are site-specific.
- Its proposal L1-L4, agreed. Its script's rule table and per-rule link counts are the fixture input.
- Rides on `story:kubernetes-kinds-table` (L2 extends that table) and on `provides` from `story:contract-documents` (L4).

## Acceptance

- L1: a data table `translation/kubernetes-links.yaml` beside the kinds table, each rule `{id, source field, target lookup, link {carries, to}}`:
  - env `value`, args, command and mounted ConfigMap text: a host that resolves to a Service (`<svc>`, `<svc>.<ns>`, `<svc>.<ns>.svc[.cluster.local]`, inside a URL or `host:port`) links to the workload the Service selects; the scheme or port gives `carries` (postgres, mysql, nats, redis, amqp, http(s), sip);
  - `valueFrom.secretKeyRef`, `envFrom` and a mounted Secret: the object that writes that Secret links the reader to the need it stands for (record_store, queue, key_value_store), and the need to its service instance;
  - a host outside the cluster becomes a layer-13 actor with `external: true`, or the service instance of a managed endpoint.
- Each link carries its evidence (object, field, rule id) into the coverage; a reference no rule resolves is listed in the coverage, never dropped.
- L2: an object kind that writes connection secrets is a row of the kinds table with `produces_secret: {name_field, kind_of_need}`; a new operator is a table row, not code.
- L3: `translate kubernetes --links <file>` reads site rules in the same shape (env name patterns, a custom URL form, a Service alias); the format table checks the file; a site rule never overrides a table rule silently (both are listed when they disagree).
- L4: when a part `provides` the contract a need names, the link goes to the need, so a self-hosted store and a managed one give the same links.
- A neutral fixture built from the consumer's rule table and counts (no names of its stack) gives the same link count per rule as the consumer's script.
