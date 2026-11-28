---
format: aep.planning-md/3
id: story:kubernetes-statefulset-headless
kind: story
status: implemented
title: A headless governing Service for each StatefulSet
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T10:32:28Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T10:32:28Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T11:02:03Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: a StatefulSet gets the headless governing Service Kubernetes expects.

## Context

- A consumer's requirement R89, relayed 2026-11-28: on a test cluster, a unit lowered to a StatefulSet had `serviceName` naming its ClusterIP Service. Kubernetes expects the governing Service of a StatefulSet to be headless (`clusterIP: None`) for the pods' stable names.

## Acceptance

- Every generated StatefulSet has `serviceName: <name>-headless`, and a Service `<name>-headless` with `clusterIP: None`, the same selector and the served ports (`publishNotReadyAddresses` left at its default) is written beside the ClusterIP Service that carries its ingress.
- The coverage report maps the stateful service to both Services and says which is the governing one.
- Golden files change only by that; `check kubernetes` stays valid; kubeconform -strict accepts the new Service.
