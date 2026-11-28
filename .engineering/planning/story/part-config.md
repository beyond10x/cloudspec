---
format: aep.planning-md/3
id: story:part-config
kind: story
status: draft
title: 'Configuration of a part: files and environment by digest'
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A production-stack consumer mapped its rendered stack into cloudspec on 2026-11-28 (design agreed; vendor-free lower layers; every kind the stack uses gets a primitive). Its per-kind table with counts stays in its private repository.
- Gap G13: configuration of a part, files and environment, named and pinned by digest. blocks/ declares config; `cloudspec-architecture/1` does not hold it.

## Acceptance

- A part accepts `config: [{name, files: {<path>: {digest}}, environment: {<k>: <v>}}]`, mounted by workloads by name; the check refuses a mount of an undeclared config and a file without a digest.
- `generate kubernetes` writes a ConfigMap per config (contents from a binding-named source by digest) and the mounts; `translate kubernetes` maps ConfigMaps to it; golden files.
