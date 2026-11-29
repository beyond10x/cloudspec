# Derived runtime ports

A runtime is whatever serves the runtime ports an architecture needs: the capabilities it takes
from the place it runs, each with its operations and its refusals. The ports are not written by
hand for an architecture; they are derived from it, construct by construct.

- **The vocabulary.** `crates/cloudspec/format/ports.yaml` (`cloudspec-ports/1`) lists the ports,
  the node ports N1-N7 and the cloud ports C1-C9 (`exec`, `node-facts`, `workloads`, `endpoints`,
  `volumes`, `images`, `devices`, `machines`, `edge`, `dns`, `certificates`, `objects`,
  `secret-store`, `zone-volumes`, `managed-services`, `network`), each with its operations and its
  own refusals, the refusals every port shares (`Unavailable`, `NotServed`, `Invalid`), and the
  ports each generate target serves. The design of each port is in
  [Platform ports](../platform-ports.md).
- **The needs of a construct.** Every construct of the format table
  (`crates/cloudspec/format/table.yaml`: a block, a kind, a field, a value of a field, each
  top-level field of the document in `document_needs` and each field of `part` in `part_needs`)
  names the ports it needs in `needs`, or says in `ports_note` why it names none or only some
  (`none: ...` when the construct needs nothing of a runtime, `unclear: ...` when the design does
  not say which port serves it). `value_needs` gives the ports of one value of a field (a text
  equal to the key, a mapping with the key, or a `kind` or `contract` equal to it, in the value
  or one level below it), and `default` the value read when a part does not carry the field. A
  need may hold under a condition, `when`: `cross_node` (a link whose two ends may run on
  different nodes: not both in scopes placed on one host, and not from a caller outside the
  architecture), `unprovided` (a contract need no other part provides, on a contract the field
  gives no ports of its own) or `public` (an endpoint of `visibility: public`).
  `task format` compiles both files into `format.json` and refuses a construct that names no port
  and says no note why, and a port `ports.yaml` does not have.
- **Examples.** A process daemon (`shape: daemon`, a service when absent) needs `workloads`, a job
  `exec`; an image by digest `images`; a volume `per` a workload `volumes`, one `in` a workload
  `zone-volumes`; a public endpoint `edge`, and on layer l7 (the default) `dns` and
  `certificates`; a part on the border `edge`; a secret, a value from a secret or a secret file
  `secret-store`; a node pool, or a scope placed on a pool, `machines`; a contract part, or a
  contract need no part of the architecture provides, `managed-services` (a need on
  `container_registry` is the image of the workload, `images`); a served port or a check over
  HTTP or TCP `endpoints`; egress, an isolated network and a link between parts on different
  nodes `network`. An external part needs nothing; a group has no runtime meaning.
- **The answer.** `cloudspec ports [--json] [--binding <file>] <architecture>` runs the check, then
  answers `{architecture, ports}`, one entry per needed port in the order of `ports.yaml`:
  `{port, id, operations, needed_by: [{part, field}]}`. A link is needed by its caller, its field
  `links[<i>].to`; a part on the border by the field `border`; with a binding, an endpoint whose
  certificate it names by `binding.certificates`. `check --json` carries the same list as
  `ports` on each architecture. Golden answers: `fixtures/ports/<case>.ports.json`.
- **The targets.** Each generate target declares the ports it serves (`targets` of
  `ports.yaml`): a target serves a port when its generator gives the constructs that need it a
  form, mapped or mapped with loss, the work left to the place the target runs or to the binding
  where its coverage says so (a cluster makes the nodes of a pool; the binding names the engine
  of a contract need). Its coverage refuses each needed port it does not serve as
  `port_not_served`, an entry with the port in `port` and the object `parts.<part>.<field>` (a
  link at `links[<i>].to`) that needs it; a target that writes one scope refuses for that scope's
  parts and links only.
