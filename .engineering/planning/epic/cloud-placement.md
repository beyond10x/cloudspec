---
format: aep.planning-md/3
id: epic:cloud-placement
kind: epic
status: draft
title: 'Where the cloud itself runs: control plane, agents and nodes as parts and machines'
relations:
- serves: vision:cloudspec
revision: 1
---
## Outcome

Where the cloud itself runs is declared in cloudspec, not assumed: its control plane, its agents
and its nodes are parts and machines of an architecture, and the same parts can move between
placements without changing.

Today (2026-11-29) the model gateway, the credential pool, the provider stub, the local model, the
weft control plane and its one agent run as plain processes of the operator's user on the
workstation, isolation `None`, loopback only.

## Order (owner decision, 2026-11-29: "we need first A, then B - then C")

1. story:machines-from-local-vm — a provider contributes machines; a local virtual machine becomes
   a node.
2. A, story:cloud-on-vm-node — a weft node in a virtual machine on the workstation, placement
   `Hosts`; the local model stays on the workstation GPU as an outside endpoint.
3. B, story:cloud-cluster-in-vm — a Kubernetes cluster inside a virtual machine, placement
   `Kubernetes`.
4. C, story:host-container-isolation — the parts that stay on the workstation run with isolation
   `Container`.

## Out of scope

Remote machines of a cloud provider (later, through the same machines contribution); GPU
passthrough into a virtual machine.
</content>
</invoke>
