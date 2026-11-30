# 7. Edge and ingress

- **7 edge**: endpoints of a scope, each on a listener of a protocol block, and the certificates
  of public entry points. An ingress of an architecture is an endpoint on its border; the route
  from an endpoint to a component is the composition's.

## Media below HTTP

Signalling and media of a call run below HTTP: UDP ports, one port on TCP and UDP, ranges of UDP
ports, an entry point with a load balancer of its own, and workloads that bind many ports on
their node's network. `architectures/l4-media.yaml` uses each form, with its binding
`architectures/l4-media.binding.yaml` (`fixtures/kubernetes/l4-media`).

### Ports below HTTP

A served port (`cloud.workloads.ServedPort`) may have one of three more addresses:

| address | what | example |
|---|---|---|
| `udp: <n>` | a UDP port | `{name: control, udp: 7000}` |
| `tcp_udp: <n>` | one port served on TCP and on UDP, under one name | `{name: sip, tcp_udp: 5060}` |
| `udp_range: [<first>, <last>]` | the UDP ports from `first` to `last`, both included | `{name: rtp, udp_range: [20000, 20009]}` |

Each is served on every address and reached on its own number. The checker refuses a number
outside 1-65535, a range that is no two such numbers with `first <= last`, a second address on
the port, and `bind` or `published` on one of them (`unknown_value`, at `parts.<part>.ports[<i>]`).
A `tcp_udp` port is a TCP port too: a link's numeric `to_port`, a frontend's `forward` and a `tcp`
check reach it.

A `udp_range` port may say `from: any` (`{name: rtp, udp_range: [20000, 20009], from: any}`):
the author opens the range to any source. It decides the rule of a range on a part beside an
`ess_system` runtime, which is otherwise open only to the peers of the links that reach it and
refused when none does ([Parts beside the runtime](runtimes.md#parts-beside-the-runtime)); a
workload's own range is open to any source either way. The checker refuses `from` with another
value or on another port (`unknown_value`, at `parts.<part>.ports[<i>]`).

The Kubernetes generator writes:

| port | container | Service |
|---|---|---|
| `udp` | `containerPort`, `protocol: UDP` | a port of `protocol: UDP` |
| `tcp_udp` | two `containerPort`s, TCP and UDP | two ports, `<name>-tcp` and `<name>-udp` |
| `udp_range` | one `containerPort` of `protocol: UDP` per number | none, with loss: a Service cannot carry a range; callers reach the pods' addresses (on the host network, the node's) |

The container ports list the TCP ports first, then the UDP ports, then each range. A UDP Service
port without a name is `udp-<n>` when the Service has several ports. A workload with a range alone
gets no Service. The network rules open each UDP port, and a range whole (`port` and `endPort`).
The coverage entry `parts.<part>.ports` names the protocols written and `parts.<part>.ports[<i>]`
each range, mapped with loss. The systemd generator maps each on a process: the process binds
it, no unit is written. The weft submission refuses each as a port (`weft_network_unsupported`),
named with its address.

### Endpoints below HTTP

An endpoint (`kind: endpoint`, block `endpoints`, layer 7) takes:

| field | what | example |
|---|---|---|
| `visibility` | `public`: callers outside the architecture reach it; `internal`: only its parts do; `node_address`: callers reach the workload behind it at the address of its node (§ Endpoints at a node's address) | `public` |
| `layer` | `l4`: a transport listener (`udp`, `tcp`) that forwards packets; `l7` (the default): an application protocol | `l4` |
| `dedicated` | `true`: a load balancer of its own; `false` (the default): the target's shared entry | `true` |
| `certificate` | on a public endpoint, its entry-point certificate: `entry-point` (the edge issues one for it) or a certificate's name (`cloud.edge.EdgeCertificate`); the field `certificate_missing` reads (§ 5 Bindings in the check) | `entry-point` |
| `host` | the DNS name callers reach it by (`cloud.edge.Endpoint.host`); the part name when absent (§ An endpoint's host) | `shop.example.test` |

The checker refuses another value of either (`unknown_value`). The Kubernetes generator writes a
dedicated endpoint as a Service of type `LoadBalancer` named after the endpoint, in the namespace
of the one workload its links reach (`from: <endpoint>`), selecting that workload's pods. Its ports
are those the links name by `to_port` (by name or number; every served port when a link names
none), each with its protocols: a `tcp_udp` port is a TCP and a UDP port of the load balancer
(mixed protocols, Kubernetes 1.26 or later); a range has no Service port (loss). The coverage of
the endpoint, of its border entry and of a link to it names `Service <namespace>/<endpoint>
(LoadBalancer)`. A dedicated endpoint whose links reach no workload or more than one, or no port a
Service carries, is refused (`dedicated_endpoint_unmapped`). An endpoint that is not dedicated
has no Kubernetes form (`block_unmapped`), unless it is a public endpoint of layer l7 before
frontends (§ An endpoint's host). The systemd generator refuses every endpoint
(`block_no_systemd_form`); the weft submission refuses it (`weft_network_unsupported`), named
with its layer and whether it is dedicated.

### Endpoints at a node's address

An endpoint of `visibility: node_address` (`layer: l4`, `story:node-address-endpoint`) puts a workload
on the host network on the border: callers reach it at the address of the node it runs on, on
the ports its pods bind there, with no load balancer between. Its links lead to that workload:

```yaml
signalling-node: {kind: endpoint, visibility: node_address, protocol: udp, layer: l4}
```

The check refuses one whose link leads to a part that is no workload with `network: host`, or
that no link leaves (`node_address_without_host_network`), and a `layer` other than `l4` or
`dedicated: true` on it (`unknown_value`). A journey enters through it like through any border
part; the single point of failure rule judges the workload behind it on its nodes: one instance
is a finding that says the failure of its node fails the journey, and instances on the host
network that serve a port count as apart over nodes. `generate kubernetes` writes no object for
it and maps it, its border entry and its links (the host port is the pod's own); it names the
endpoint on the workload's objects in the annotation `cloudspec/node-address`. `translate
kubernetes` reads such an endpoint back from that annotation, and from a pod on the host network
that serves a port no Service fronts (a UDP range above all), as `<workload>-node`.
`architectures/node-address.yaml` holds the journey caller, endpoint, signalling, media.

### An endpoint's host

An endpoint names the DNS name callers reach it by in `host` (`cloud.edge.Endpoint.host`,
`story:endpoint-host`); without one its host is its part name:

```yaml
www: {kind: endpoint, visibility: public, protocol: https, host: shop.example.test}
backoffice: {kind: endpoint, visibility: public, protocol: https}
```

The check refuses a `host` that is no DNS name (`endpoint_host_form`): labels of 1 to 63
lower-case letters, digits and `-`, each beginning and ending with a letter or a digit, joined by
dots, 253 characters at most, with no dot at the end and no wildcard. It refuses two endpoints of
layer l7 on one host and one path (`endpoint_host_path_twice`), naming both: the path of an
endpoint is the route `path` of each part its links reach, `/` for a part without a route, and
an endpoint with no `host` counts on its part name. One host on two paths is two routes.

`generate kubernetes` writes a public endpoint of layer l7 that is not dedicated, and whose
links reach only frontends with an Ingress, as the host of a rule of each such frontend's
Ingress: one rule per endpoint before the frontend, in the order of the parts, each with the
frontend's paths. A frontend with no endpoint before it keeps one rule with no host. The
coverage maps the endpoint, its border entry and each link to it to `Ingress <namespace>/<frontend>
spec.rules[<i>].host`. Such an endpoint needs the runtime ports `dns` and `certificates`, which
plain manifests do not serve: the record that points the host at the cluster's ingress and the
host's certificate are the target's, and the coverage lists both with loss at
`parts.<endpoint>.layer` instead of refusing them. `translate kubernetes` reads an Ingress's hosts
as a loss, so the endpoint does not come back. `architectures/endpoint-host.yaml` (golden
`fixtures/kubernetes/endpoint-host/`) has one endpoint that names its host and one that does not.

### Host network

A workload of kind `service`, `agent` or `frontend` may need `network: host`
(`cloud.workloads.Workload.network`, `cloud.workloads.NetworkNeed`, beside `isolated`): it runs
on its node's own network and its ports are the node's. It is a placement need, granted by the
binding per workload:

```yaml
grants:
  host_network: [signalling, media]
```

Admission refuses a workload that needs the host network and that the binding does not grant it
(`host_network_ungranted`, at `parts.<part>.network`): `generate kubernetes` without a binding, or
with a binding that does not name the part, writes nothing. Granted, the pod spec gets
`hostNetwork: true` and `dnsPolicy: ClusterFirstWithHostNet` (it keeps the cluster's names), with
loss: the network rules of most network plugins do not select a pod on the host network. A grant
of a part that does not need it is listed with loss and writes nothing. The checker refuses
another value of `network` (`unknown_value`). The systemd generator refuses a service, an agent
and a frontend as a whole, its need with it; a process takes no `network` (`unknown_field`). The
weft submission refuses it by name (`weft_host_network_unsupported`).

A workload on the host network that serves a port has its instances on distinct nodes: two of
them would bind the same port of one node, and the scheduler places no such pair together. The
architecture check reads that as a required spread over nodes (§ Journeys and single points of
failure).
