---
format: aep.planning-md/3
id: story:shared-volume
kind: story
status: archived
title: A volume shared by several workloads
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 2
transitions:
- {from: "draft", to: "archived", at: "2026-11-30T13:30:45Z", actor: "human:operator", revision: 2}
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A consumer mapped a rendered production stack (518 objects, 342 of them custom resources) into cloudspec on 2026-11-28 and found generic-block gaps. The owner's rule: the lower layers are vendor-free; a Kubernetes or vendor kind is only translator input or a binding. Design agreed with the consumer on 2026-11-28. Fixtures are synthetic and neutral; the consumer keeps its real render as a private acceptance test.
- Gap G7: one volume mounted by several workloads (read-write-many, a network file system class), beside per-replica volumes. The storage class is the binding's.

## Acceptance

- A resource `volume {access: read_write_many, size, class: {durability, access, performance}}` may be mounted by several parts (the vendor storage class is chosen by the binding from `class`); the check refuses a second mount of a read_write_once volume.
- `generate kubernetes` writes one PersistentVolumeClaim with ReadWriteMany and the class from the binding; golden files.
