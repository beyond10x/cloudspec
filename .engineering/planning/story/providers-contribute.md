---
format: aep.planning-md/3
id: story:providers-contribute
kind: story
status: draft
title: A provider registered at run time contributes machines or offerings
relations:
- serves: vision:cloudspec
revision: 1
---
## Outcome

A provider is registered at run time, not written into the specification: an operator adds a provider
with a secret reference, and what it can make (machines with devices, or hosted offerings of a
contract) becomes capacity and offerings that architectures bind to.

## Acceptance

- Layer 2 declares a provider: a name, a kind of what it contributes (`machines`, `offerings`, or
  both), the secret it authenticates with (a reference to a layer-6 secret, never a value), and its
  state (Registered, Ready, Failing, Retired). Commands: register, verify (the runtime reports the
  credential works), retire; scenarios for each outcome.
- The closed placement list (`Local | Hosts | Aws | Kubernetes`) gives way to placements a provider
  contributes; no product name stays in `blocks/`.
- A provider of `machines` contributes instance families with their devices (kind, count, memory)
  to node pools; a node pool may name a provider and a device requirement.
- A provider of `offerings` publishes layer-8 offerings of a contract (`model_endpoint` first) with
  their declared guarantees and limits; an architecture's `model_endpoint` need binds to such an
  offering or to a runtime of role `model-runtime` placed on the provider's machines.
- `ports.yaml` names what a runtime serves for it (`machines`, `devices`, `managed-services`), and
  the docs describe the two paths: machines plus a model runtime, or a hosted offering.
