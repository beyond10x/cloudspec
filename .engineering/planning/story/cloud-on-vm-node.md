---
format: aep.planning-md/3
id: story:cloud-on-vm-node
kind: story
status: draft
title: 'A: the gateway and pool on a weft node in a virtual machine'
relations:
- decomposes: epic:cloud-placement
- depends_on: story:machines-from-local-vm
revision: 1
---
## Outcome

Step A of epic:cloud-placement: the model gateway and the credential pool run on a weft node inside
a virtual machine on the workstation, placement `Hosts`; the local model stays on the workstation's
GPU and is reached as an outside endpoint.

## Acceptance

- `architectures/model-gateway-vm.yaml`: a cloud of placement `Hosts` with one node, a machine of
  the local virtual machine provider (story:machines-from-local-vm); the gateway and pool parts on
  it; the local model as an outside endpoint of `model_endpoint` on the workstation, reached over
  the link between machine and workstation.
- The weft control plane and agent are parts of the document (where the cloud itself runs is
  declared, not assumed).
- `cloudspec check` passes it; `cloudspec ports` lists the machine and the outside endpoint;
  `generate weft` maps it or refuses by name what weft does not serve yet, with a golden answer.
- docs/examples.md: what moves from model-gateway-host.yaml to this document, and what stays.
- Depends on: story:machines-from-local-vm.
</content>
</invoke>
