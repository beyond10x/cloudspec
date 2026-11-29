---
format: aep.planning-md/3
id: story:local-model-runtime
kind: story
status: implemented
title: A part requires a device and a host runs a local model runtime
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T04:12:52Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T04:12:52Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T04:12:52Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A part can require a device (a GPU) and an architecture can run a model runtime on its own host:
the gateway's host variant gains a local model runtime that provides `model_endpoint`, routed beside
the remote provider, and `cloudspec ports` says it needs the `devices` port.

## Acceptance

- A workload or process part may state `devices: [{kind: gpu | accelerator, count: <n>, memory?: <size>}]`
  (from `cloud.inventory.Device`); the format table names its need `devices`; the check refuses an
  unknown kind and a count below 1 by name, each with a broken example. `generate kubernetes` maps a
  GPU to a resource limit (the resource name comes from the binding, never from the
  architecture), `generate systemd` refuses or maps it by name, `generate weft` passes it through.
- `architectures/model-gateway-host.yaml` gains a part `local-models`: a process daemon that provides
  `model_endpoint` on a port, with `devices: [{kind: gpu, count: 1}]` marked optional or a note why
  not; the gateway gets a second upstream need linked to it and a route sending local model names
  there. No program or product is named; the fixture binding gives it a placeholder program.
- `cloudspec ports` on the host variant lists `devices`; the weft golden is regenerated.
- The workloads page and the hosts page describe devices and the local model runtime.
