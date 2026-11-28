---
format: aep.planning-md/3
id: story:workload-processes
kind: story
status: draft
title: 'Several processes in one workload: main, sidecars, init steps'
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A consumer mapped a rendered production stack (518 objects, 342 of them custom resources) into cloudspec on 2026-11-28 and found generic-block gaps. The owner's rule: the lower layers are vendor-free; a Kubernetes or vendor kind is only translator input or a binding. Design agreed with the consumer on 2026-11-28. Fixtures are synthetic and neutral; the consumer keeps its real render as a private acceptance test.
- Gap G4: 11 units run 2 or 3 processes together; 6 have ordered init steps. The list is named `processes` on a container workload; it does not change `kind: process` (a host process).

## Acceptance

- A workload accepts `processes: [{name, role: main | sidecar | init, order?, package}]`; the check refuses zero or two main processes, an init without order, and duplicate names.
- `generate kubernetes` writes containers and ordered initContainers; `translate kubernetes` reads them back to the same list; golden files.
