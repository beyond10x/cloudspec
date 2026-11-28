---
format: aep.planning-md/3
id: story:cloudspec-diff
kind: story
status: draft
title: Diff two architectures
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:translation`.

## Context

- A consumer mapped a rendered production stack (518 objects, 342 of them custom resources) into cloudspec on 2026-11-28 and found generic-block gaps. The owner's rule: the lower layers are vendor-free; a Kubernetes or vendor kind is only translator input or a binding. Design agreed with the consumer on 2026-11-28. Fixtures are synthetic and neutral; the consumer keeps its real render as a private acceptance test.
- Gap G11: one base chart, several environments differing in values; one architecture per environment render, no overlay format.

## Acceptance

- `cloudspec diff <a> <b>` lists parts, links and settings added, removed and changed, deterministic, exit 0 when equal and 1 otherwise; golden output for two fixture environments.
