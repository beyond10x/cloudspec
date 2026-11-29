---
format: aep.planning-md/3
id: story:runtime-ports
kind: story
status: implemented
title: The runtime ports an architecture needs are derived from the format table
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T00:02:38Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T00:02:38Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T00:02:38Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The contract a runtime must serve is derived from the architecture, not written by hand: compiling
an architecture document gives the set of runtime ports it needs, each with the parts and fields
that need it. "Runtime" is the abstract name for whatever serves them.

## Design

- The port vocabulary moves out of prose into `crates/cloudspec/format/ports.yaml`
  (`cloudspec-ports/1`): each port (today the node ports N1-N7 and the cloud ports C1-C9 of
  `docs/platform-ports.md`) with its operations and its refusals.
- Each construct of the format table (`crates/cloudspec/format/table.yaml`: a block, a kind, a
  field, an enum value) names the port or ports it needs, `needs: [<port>, ...]`. Examples: a
  process workload needs `workloads`; a job needs `exec`; an image by digest needs `images`; a
  volume `per` a workload needs `volumes`, a volume `in` a workload needs `zone-volumes`; a public
  endpoint needs `edge`, `dns` and `certificates`; a secret file needs `secret-store`; a node pool
  needs `machines`; a contract need bound to a managed service needs `managed-services`; a link
  between parts on different nodes needs `network`.
- `task format` compiles `ports.yaml` and the `needs` of the table into `format.json`, as it does
  the table today; a test fails when a construct of the table names no port and says no note why.
- `cloudspec ports <arch> [--binding <file>] [--json]` answers the derived set:
  `{port, operations, needed_by: [{part, field}]}` per port. `check --json` carries the same set
  as `ports`.
- Each generate target (kubernetes, systemd, weft) declares the ports it serves; its coverage
  refuses a needed port it does not serve by name (`port_not_served`, naming the port, the part
  and the field).

## Acceptance

- `cloudspec ports` on `architectures/host-daemon.yaml`, on a bundle with a public endpoint and
  on a container example (architectures/registry.yaml) gives the ports above, each with its parts; the answers
  are golden fixtures.
- Every construct of `table.yaml` names its ports or carries a note; the test that holds this
  fails first.
- `docs/platform-ports.md` § 2 takes its port list from `ports.yaml` (a test holds the two
  together), and `docs/cli.md` documents `cloudspec ports`.
- A generate target's coverage names every needed port it does not serve.
