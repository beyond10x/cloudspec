---
format: aep.planning-md/3
id: story:host-container-isolation
kind: story
status: draft
title: 'C: parts on the workstation run with isolation Container'
relations:
- decomposes: epic:cloud-placement
- depends_on: story:cloud-cluster-in-vm
revision: 1
---
## Outcome

Step C of epic:cloud-placement: parts that stay on the workstation run with isolation `Container`
under placement `Hosts`, so no part of the cloud runs unsandboxed as the operator's user.

## Acceptance

- `architectures/model-gateway-host.yaml` (or a variant) sets isolation `Container` on its parts;
  `cloudspec check` passes it and refuses a part whose binding names no image digest for a container.
- `generate weft` maps container isolation on a host node, or refuses it by name until the runtime
  serves it; the runtime ports page says which.
- docs/layers/hosts.md says how isolation `Container` reads on a host.
- Depends on: story:cloud-cluster-in-vm (owner order A, B, C).
</content>
</invoke>
