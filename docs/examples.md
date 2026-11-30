# Examples

The hand-written architectures lie in
[`architectures/`](https://github.com/beyond10x/cloudspec/tree/main/architectures), one per file.
Each passes the check. Beside an architecture lie the files it is used with, each with its own
suffix: `<name>.binding.yaml` (the `--binding` file of `generate` and `render`),
`<contract>.contract.yaml` (a contract document it names) and `<name>.load.yaml` (a load profile
for `check --load` and `simulate`). Every part names what it is with `kind:` alone (`kind: service`,
`kind: scope`, `kind: endpoint`); its block is worked out from the kind. The format of each field is
in [The architecture format](layers/layout.md).

Try any of them with the check first:

```console
cargo run -p cloudspec -- check architectures/node-pools.yaml
```

## Start here

| architecture | what it shows |
|---|---|
| [`minimal.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/minimal.yaml) | the smallest valid architecture: one scope holds one service workload with a volume per instance, reached by a customer outside. Each file under `broken/` is this one with one rule broken |
| [`groups.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/groups.yaml) | a shop of 40 parts in 6 groups. Groups have no runtime meaning: every generator gives the same output with them stripped |
| [`tiers.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/tiers.yaml) | a shop in four strict tiers, edge, application, domain and data: every link flows from a tier to the same tier or the one below it, or a tier it lists in `reaches`, and the drawing has one band per tier. Tiers have no runtime meaning: every generator gives the same output with them stripped |
| [`journeys.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/journeys.yaml) | a shop with two journeys, browse and checkout; the check finds each kind of single point of failure once. `journeys.load.yaml` beside it is a load profile of both journeys for `simulate`. The replicas of search (3 to 6) and of payments (2, 3 or 4) are values a search may change, `{value, vary}` |

## Kubernetes

| architecture | what it shows |
|---|---|
| [`node-pools.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/node-pools.yaml) | a shop on three node pools: an autoscaled general pool over three zones, a tainted arm64 pool, a fixed pool in one zone; node selectors, pool affinity and tolerations |
| [`scope-pools.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/scope-pools.yaml) | a scope that allows two node pools, an amd64 default and an arm64 pool; each workload runs on the pool chosen for it |
| [`l4-media.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/l4-media.yaml) | a call service reached below HTTP: UDP signalling through an L4 endpoint with its own load balancer, a UDP port range for media, the host network granted by its binding |
| [`node-address.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/node-address.yaml) | a call service reached at the address of the node it runs on, with no load balancer between |
| [`cluster-api.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/cluster-api.yaml) | a controller with a need on the cluster API, whose pod mounts the service account token, beside a worker without one |
| [`registry.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/registry.yaml) | images that are no addresses: a need on a container registry with a digest, and a build context an image build provider builds |
| [`refs.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/refs.yaml) | one workload that declares one secret and one egress destination by name, the declared input of the manifest check |
| [`workload-config.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/workload-config.yaml) | a service and an agent with each form of environment, arguments and secret files; a secret is named, never given a value; its binding gives the service one more variable, `REGION`, per install ([Programs](layers/hosts.md#programs)) |
| [`workload-scratch.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/workload-scratch.yaml) | a service, an agent and a frontend, each with a writable scratch directory and no claim behind it |
| [`agents.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/agents.yaml) | an agent workload in each shape, written by hand: persistent (`service`), on a calendar rule (`schedule`) and run once (`job`); each names its agent document and its runtime image by digest ([Agent package](layers/workloads.md#agent-package)) |

## Hosts and systemd

| architecture | what it shows |
|---|---|
| [`host-daemon.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/host-daemon.yaml) | a build-pool daemon on a workstation with a leased build node: a host process run as the deploying user, a unix socket, a FIFO, a status page on loopback, trees pushed and products pulled back over ssh. `generate systemd` writes the units of each scope; `generate kubernetes` refuses each process by name |
| [`host-pool.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/host-pool.yaml) | the units a build-pool daemon runs with, reproduced from the architecture and its binding: reload in place, stop timeouts, a privileged pre-start, a template unit |
| [`host-services.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/host-services.yaml) | two placed scopes, a workstation and a leased build node, each with a service that mounts a host directory, and a toolchain parity between them |
| [`groups-host.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/groups-host.yaml) | a build pool on a workstation and a leased build node, in groups |
| [`workload-config-host.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/workload-config-host.yaml) | a host process and a service on one build node with environment and secrets; systemd maps the text environment and refuses each secret form by name |
| [`host-secrets.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/host-secrets.yaml) | a system daemon and a user daemon on one build node that read secrets; systemd loads each from the host's credential store as a credential and writes no value into a unit ([Secrets](secrets.md)) |
| [`workload-scratch-host.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/workload-scratch-host.yaml) | two host processes with scratch directories: a runtime directory in memory, a state directory on disk |

## Contracts and ESS systems

| architecture | what it shows |
|---|---|
| [`hosted-contract.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/hosted-contract.yaml) | a contract named from a file beside the architecture (`job_queue.contract.yaml`): a queue provides it, a worker needs it |
| [`ess-system.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/ess-system.yaml) | two workloads of kind `ess_system`, each run by the runtime its binding gives to its need on `ess_runtime`; one runs a domain at a full revision with two replicas, a scale rule, a secret by name and its configuration; the other keeps its state on a claim and delivers its events to a service beside it |
| [`model-gateway.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/model-gateway.yaml) | a model gateway with a credential pool, the target model: a group provides `model_endpoint` through the gateway's port, the gateway routes each model to its upstream need, the hosted provider or a local model runtime that asks for an optional GPU, and an `ess_system` runs the credential pool of `blocks/` ([Groups that provide a contract](layers/composition.md#groups-that-provide-a-contract), [Credential pool](layers/services.md#credential-pool)) |
| [`model-gateway-host.yaml`](https://github.com/beyond10x/cloudspec/blob/main/architectures/model-gateway-host.yaml) | the same model gateway on one host: gateway, pool and a local model runtime that asks for an optional GPU as host daemons on one placed scope, each linked by its port; which model goes to the local runtime is the gateway program's configuration ([A local model runtime](layers/hosts.md#a-local-model-runtime)); no program is named, so a generator refuses each process for its missing command until a binding gives it one ([Programs](layers/hosts.md#programs)) |

## Broken on purpose

[`architectures/broken/`](https://github.com/beyond10x/cloudspec/tree/main/architectures/broken)
holds one architecture per rule of the check, valid except for that rule. The list is in
[Rules of the check](cli.md#rules-of-the-check).

## Outputs

The golden outputs of the generators and translators, which the tests compare byte for byte, lie
under [`fixtures/`](https://github.com/beyond10x/cloudspec/tree/main/fixtures): `kubernetes/` (manifests and
coverage), `systemd/` (units), `weft/` (weft submissions), `cloudspec/` (architectures the
translators wrote) and `render/` (page models).
