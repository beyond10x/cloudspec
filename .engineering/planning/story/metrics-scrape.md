---
format: aep.planning-md/3
id: story:metrics-scrape
kind: story
status: draft
title: A metrics port and path per workload
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A consumer mapped a rendered production stack (518 objects, 342 of them custom resources) into cloudspec on 2026-11-28 and found generic-block gaps. The owner's rule: the lower layers are vendor-free; a Kubernetes or vendor kind is only translator input or a binding. Design agreed with the consumer on 2026-11-28. Fixtures are synthetic and neutral; the consumer keeps its real render as a private acceptance test.
- Gap G9: most units expose metrics on one port and path; monitor objects describe the scrape.

## Acceptance

- A workload accepts `metrics: {port, path}` in the observability block; the check refuses a metrics port the workload does not serve.
- `translate kubernetes` maps pod and service monitor kinds to it through the kinds table; `generate kubernetes` writes the target's scrape form when the binding names one, else maps with loss.
