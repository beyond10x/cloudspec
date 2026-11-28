# cloudspec

cloudspec is the specification level for infrastructure and cloud architectures. It declares the
building blocks a cloud architecture is made of (zones, node pools, nodes, workloads, volumes,
buckets, endpoints, secrets, identity, managed services such as queues and databases) as an
executable specification, composes them into architecture documents, and scores each
architecture with KPIs per block: the throughput of a queue, the failure rate of an endpoint, the
cost of a node pool.

Status: planning. No specification and no code exist yet. The plan is in `.engineering/`, the
vision in [`docs/vision.md`](docs/vision.md), and what moves here from other repositories in
[`docs/boundary.md`](docs/boundary.md).

## What it is meant to do

- Describe an architecture from building blocks in layers, with the actors that use it.
- Check an architecture against the blocks before anything is built.
- Simulate it, including load tests and faults, and search for a better variant (hill climbing
  over the choices an architecture leaves open).
- Read a running Kubernetes cluster and derive its architecture: entry points, every service,
  workload and job, databases, hosted and managed services, and what lies outside the cluster.
- Remodel an existing environment: change the derived architecture and get the changes to apply.
- From one architecture and a configuration, name the ports a target must serve, and deploy to a
  runtime (plain Kubernetes, substrate) or to a vendor's managed services.
- A studio to explore architectures, run evaluations and search.

## What it is not

- Not a cloud and not a runtime. It runs nothing in production; a target does.
- Not a vendor's infrastructure-as-code tool. It hands a target the ports and the configuration
  it needs and records what the target observed.
- Not a multi-tenant product. Tenants, accounts, billing and a management API belong to the
  product built on it.

## Where it sits

| repository | role |
|---|---|
| [ESS](https://github.com/beyond10x/ess) | the specification language and toolchain cloudspec is written in; also reads a live Kubernetes cluster into `infra-ir` (`ess import kubernetes`) |
| cloudspec | building blocks, architecture documents, KPIs, simulation and search, ingestion, ports |
| [weft](https://github.com/beyond10x/weft) | a product built on cloudspec: one cloud architecture, deployed to a target, that runs a multi-tenant service where operators run the cloud and tenants deploy their workloads |
| [substrate](https://github.com/beyond10x/substrate) | a runtime on one node (confined processes and workspaces) that a realization may target |
| [agenticspec](https://github.com/beyond10x/agenticspec) | the same approach for agent sessions; cloudspec follows its layout |

## Develop

```console
task check
```

validates the planning store and, once `blocks/` exists, the specification. `AGENTS.md` holds
the rules for changes.
