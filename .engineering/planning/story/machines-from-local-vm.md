---
format: aep.planning-md/3
id: story:machines-from-local-vm
kind: story
status: draft
title: A provider contributes machines; a local virtual machine becomes a node
relations:
- decomposes: epic:cloud-placement
revision: 1
---
## Outcome

A provider that contributes `machines` makes nodes: the local virtual machine provider turns a
request for a machine (CPUs, memory, disk, an image by digest) into a node of a cloud, and retiring
the provider retires its machines.

## Acceptance

- `cloud.providers`: a provider contributing `machines` answers a machine request; the request,
  its states (Requested, Running, Failed, Retired) and the node it becomes are entities with
  scenarios for every outcome; a provider not Ready or not contributing machines is refused by name.
- `cloud.infrastructure`: a node records the machine it runs on; a node of a retired machine is
  drained (or an OPEN names the ESS gap).
- The provider kind for a local virtual machine names no product; the image is a digest.
- docs/layers (infrastructure, platform) say how a machine becomes a node.
- First story of epic:cloud-placement.
</content>
</invoke>
