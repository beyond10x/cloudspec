---
format: aep.planning-md/3
id: story:cloud-cluster-in-vm
kind: story
status: draft
title: 'B: the gateway and pool on a Kubernetes cluster in a virtual machine'
relations:
- decomposes: epic:cloud-placement
- depends_on: story:cloud-on-vm-node
revision: 1
---
## Outcome

Step B of epic:cloud-placement: the same gateway architecture runs on a Kubernetes cluster inside a
virtual machine on the workstation, placement `Kubernetes`, with the local model still an outside
endpoint on the workstation.

## Acceptance

- `architectures/model-gateway-cluster.yaml` (or a binding of the A document): a cloud of placement
  `Kubernetes` whose nodes are machines of the local virtual machine provider; the gateway and pool
  parts as workloads; the local model as an outside endpoint.
- `cloudspec check` passes it; `generate kubernetes` with its binding writes the manifests and maps
  every part, refusing by name what it cannot; a golden output under fixtures/.
- The difference from A is stated in one place (docs/examples.md): what changes when the placement
  changes and the parts do not.
- Depends on: story:cloud-on-vm-node (owner order A, B, C).
</content>
</invoke>
