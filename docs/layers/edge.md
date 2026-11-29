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

The checker refuses another value of either (`unknown_value`). The Kubernetes generator writes a
dedicated endpoint as a Service of type `LoadBalancer` named after the endpoint, in the namespace
of the one workload its links reach (`from: <endpoint>`), selecting that workload's pods. Its ports
are those the links name by `to_port` (by name or number; every served port when a link names
none), each with its protocols: a `tcp_udp` port is a TCP and a UDP port of the load balancer
(mixed protocols, Kubernetes 1.26 or later); a range has no Service port (loss). The coverage of
the endpoint, of its border entry and of a link to it names `Service <namespace>/<endpoint>
(LoadBalancer)`. A dedicated endpoint whose links reach no workload or more than one, or no port a
Service carries, is refused (`dedicated_endpoint_unmapped`). An endpoint that is not dedicated
has no Kubernetes form, as before (`block_unmapped`). The systemd generator refuses every endpoint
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
