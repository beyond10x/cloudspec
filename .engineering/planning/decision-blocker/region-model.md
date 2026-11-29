---
format: aep.planning-md/3
id: decision-blocker:region-model
kind: decision-blocker
status: open
title: Nobody has decided whether a region is a group of zones of one cloud or a cloud of its own
relations:
- blocks: epic:resilience-and-networking
revision: 1
---
## Question

What is a region: a group of zones inside one cloud, or a cloud of its own?

The epic asks for failover between replicas, zones and regions, active-passive and active-active.
What exists:

- `blocks/2-infrastructure/infrastructure.yaml`, `cloud.infrastructure.Zone`: "A failure domain
  of one cluster", relation `cluster` (references `cloud.infrastructure.Cloud`, one).
- The same file, `cloud.infrastructure.NodePool`, relation `in_zones` (references
  `cloud.infrastructure.Zone`, many).
- No ESS document declares a region, and no architecture spans more than one cloud.

Relations nobody has decided:

| relation | open |
|---|---|
| Region -> Zone | a region owns its zones (one-to-many), or a zone names no region |
| Region -> Cloud | one region per cloud, or one cloud over several regions |
| Architecture -> Cloud | one architecture in one cloud, or across several (failover between regions needs either several clouds or several regions in one) |

## Options

- A (default): one cloud per region. A region is a name a cloud carries
  (`cloud.infrastructure.Cloud`); zones stay inside one cloud; an architecture spans regions
  through scopes placed in different clouds, and failover between regions is failover between
  those scopes.
- B: a region groups zones of one cloud: a new entity `cloud.infrastructure.Region` owned by the
  cloud and owning its zones; a node pool may span the zones of one region.

## What it blocks

Failover between regions in `epic:resilience-and-networking` (active-passive and active-active
across regions) and a `region_loss` fault. Not behind it: failover between replicas and zones,
`story:active-passive-failover`, and the `zone_loss` fault of `story:failure-domain-faults`.
