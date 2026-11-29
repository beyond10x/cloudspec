---
format: aep.planning-md/3
id: epic:resilience-and-networking
kind: epic
status: draft
title: Ingress, DNS, load balancing, link and endpoint protection, failover, disruption budgets and fault injection
relations:
- serves: vision:cloudspec
revision: 1
---
## Outcome

An architecture says how its traffic is named, balanced and protected, and how it is tested
against faults: DNS, load balancing, the protection of each link and endpoint (timeouts, retries,
circuit breakers, rate limits), failover, disruption budgets, and fault injection against a
running deployment. Each construct is declared in `blocks/` in the layer the layer rule allows,
checked by `cloudspec check`, used by `cloudspec simulate` where it changes the load model,
mapped or refused by name by each generate target (kubernetes, systemd, weft), and names the
runtime ports it needs. The documentation says all of it.

## Scope

- Ingress: which port is open on an endpoint, with which protocol, and where each request goes:
  a route (host, path, method or header match, port, protocol, TLS) from an endpoint on the
  border to any border part and port, not only a frontend's (today the format has `route` only on
  a frontend, `crates/cloudspec/format/table.yaml:166`, while `cloud.architecture.Route` exists in
  `blocks/9-composition/architecture.yaml:365`); `translate kubernetes` keeps an Ingress's hosts
  and paths as routes (today a loss, `docs/layers.md:1336`); `generate kubernetes` writes them.
- DNS: the names an endpoint answers to, records, a zone it belongs to, TTL, and failover of a
  name between targets by health.
- Load balancing: the balancing method, health-based target selection, session affinity,
  connection draining, and the health check the balancer uses (beside the workload's own
  `ready`, `alive` and `startup` checks).
- Link protection: a timeout per link and per attempt, the retry policy (exists: `retry`,
  `on_failure`), a circuit breaker (threshold, open interval, half-open probes), bulkheads
  (concurrency per caller), and outlier ejection.
- Endpoint protection: rate limits and quotas per caller, request size and connection limits.
- Failover: between replicas, zones and regions; active-passive and active-active.
- Disruption budget: how many instances may be down for planned work (existing draft
  `story:disruption-budget`, which also names vertical sizing and cluster rights: keep only the
  budget here, or relate).
- Fault injection: an experiment (layer 12 `experiment`) that injects named faults into a running
  deployment (latency, error, abort, node loss, network partition, DNS failure, dependency
  outage) with a steady-state hypothesis, a blast-radius bound and an abort condition; the same
  faults in `cloudspec simulate` and in the specification explorer (`cloudspec-sim`, which has
  duplicate, drop, node loss and clock today).
- The runtime ports these need (`crates/cloudspec/format/ports.yaml`), e.g. `dns`, `edge`,
  `network`, and a fault-injection port if one is needed; which generate target serves which.

## Rules

- No runtime product is named in the design; a runtime is whatever serves the ports.
- A block carries no product concept (no tenant, account, price, vendor).
- Each construct in the layer the layer rule allows; a lower block never names a higher one.
- Every noun declared in `blocks/` before code uses it; one domain file has one owner at a time.
- Existing constructs are extended, not duplicated: endpoints (layer 7 `edge`, `visibility`),
  links (`on_failure`, `retry`, `criticality`), checks, journeys and single points of failure,
  spread, node pools and failure domains, simulate's load model.
