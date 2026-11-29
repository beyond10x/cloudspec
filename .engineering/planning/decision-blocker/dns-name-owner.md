---
format: aep.planning-md/3
id: decision-blocker:dns-name-owner
kind: decision-blocker
status: open
title: Nobody has decided who owns a DNS name beyond the host of an endpoint, or how many endpoints one name may point at
relations:
- blocks: epic:resilience-and-networking
revision: 1
---
## Question

Who owns a DNS name beyond the host of an endpoint, and how many endpoints may one name point at?

The epic asks for the names an endpoint answers to, records, a zone it belongs to, a TTL, and
failover of a name between targets by health. What exists:

- `blocks/7-edge/edge.yaml`, `cloud.edge.Endpoint`: one field `host` (type `cloud.edge.Host`), and
  `cloud.edge.AddEndpoint` outcome `host-taken`: one endpoint per host. The block comment reads
  "An Endpoint is one public host".
- The same file, `cloud.edge.AddEndpoint`: "OPEN: how an account proves it controls a host (DNS
  record, delegated zone) and which domain keeps that proof".
- No ESS document in `blocks/` declares a DNS zone or a record.

Relations nobody has decided:

| relation | open |
|---|---|
| DNS name -> Endpoint | owned by the endpoint and removed with it (an alias), or a record that points at it and outlives it; one endpoint per name, or several (failover between targets needs several) |
| DNS zone -> Scope | a scope owns the zone, or the place the architecture runs (the binding); one zone for the endpoints of one scope, or of several |

## Options

- A (default): a zone is a part of kind `dns_zone` in one scope (layer 7, referencing
  `cloud.scope.Scope` as an endpoint does). A record is a value of the zone naming one or more
  endpoints of that scope, with a TTL and an order for failover by health. An endpoint keeps its
  one host, which must fall inside a zone of its scope when the architecture declares one.
- B: names belong to the endpoint (`names: [...]` with a TTL), removed with it; no zone is
  modelled (the zone is the binding); failover between endpoints is not a DNS construct.

## What it blocks

The DNS part of `epic:resilience-and-networking`: further names, records, zones, TTL, failover of
a name by health, and a `dns_failure` fault that names a record. Not behind it:
`story:endpoint-names` (one host per endpoint, already declared) and the `dns_failure` fault
against an endpoint host in `story:failure-domain-faults`.
