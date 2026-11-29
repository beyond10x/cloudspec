---
format: aep.planning-md/3
id: story:service-discovery
kind: story
status: draft
title: A link resolves its callee through declared service discovery
relations:
- serves: vision:cloudspec
- decomposes: epic:resilience-and-networking
revision: 1
---
## Outcome

How a part finds the instances of the part it links to is declared, not left to whatever the target
happens to do: every link resolves through service discovery, a runtime port with its own
operations and refusals, and the check and simulate see it.

## Acceptance

- Layer 7 (`edge`) or 6 (`platform`) declares a service name per part and port reached by a link,
  its instances (address, port, zone, health) and the operations: register an instance, deregister
  it, resolve a name to its healthy instances, watch a name for changes. Refusals by name: a name no
  part serves (`name_unknown`), no healthy instance (`no_instance`). Scenarios for every outcome.
- A link names how the caller learns the address, weakest first: `fixed` (written at deploy time),
  `resolved` (a name resolved per connection), `watched` (the caller keeps the instance list and
  balances itself). Without the field a link is `resolved`.
- `ports.yaml` gains a port `discovery` (resolve, watch, register, deregister); a link needs it
  unless it is `fixed`; a cross-node link needs it with `network`. `cloudspec ports` lists it, and a
  target that does not serve it refuses by `port_not_served`.
- The generate targets state how they serve it: kubernetes by Service names and EndpointSlices,
  systemd by fixed addresses on one host (`resolved` and `watched` refused by name across hosts).
- `simulate` models discovery: a resolve takes a declared time, a watch sees a change after a
  declared delay, and a removed instance keeps receiving calls until the caller sees the change; a
  KPI counts calls sent to a gone instance.
- One documentation page in the format section, linked from links and endpoints.
