---
format: aep.planning-md/3
id: story:kubernetes-no-default-api-token
kind: story
status: implemented
title: No cluster API token in a generated workload unless declared
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T09:18:11Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T09:18:11Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T09:56:26Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: a generated workload gets no cluster API credential unless it asks for one.

## Context

- A consumer's requirement R86, relayed 2026-11-28: on a test cluster, a pod generated from a bundle unit mounted the service account token by default.
- The architecture names the access a part needs. The cluster API is one more need: a workload need on contract `cluster_api`. In a bundle, that is a unit declaring it.

## Acceptance

- Every generated pod spec carries `automountServiceAccountToken: false`, unless its part declares a `cluster_api` need. Then the value is `true`, and the coverage report maps the need to it.
- The coverage report names, per workload, which was written ("cluster API token not mounted" or "mounted for the declared cluster_api need").
- The golden files change only by that field. A fixture with a `cluster_api` need gives `true`.
