---
format: aep.planning-md/3
id: story:groups-and-storage-gaps
kind: story
status: implemented
title: Groups and storage units are created and removed without dead outcomes or stuck states
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:27:36Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T15:27:37Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T15:27:38Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Groups and storage units of a formation can be created and removed without a dead outcome, a
dangling reference or a unit stuck in Provisioning, so a runtime that implements the commands
follows the spec without guessing.

Found 2026-11-29 by the runtime team while building CreateGroup, RemoveGroup and the storage deletes
(eight gaps).

## Acceptance

- architecture: RemoveGroup and AddToBorder have no outcome that an earlier outcome always takes
  first; CreateGroup refuses a parent that names no part or group of the formation, or the group
  itself; RemoveGroup refuses a group that other groups name as parent.
- claims/resources: a cluster-wide bucket's provisioning is reported by an actor that owns cluster
  scope, not only by a node agent.
- A Volume, Filesystem or Bucket in Provisioning can be deleted (cancelled); a unit whose
  provisioner never reports does not stay there for good.
- A Filesystem or Bucket under an Active binding cannot be deleted, whatever the state of its claim.
- DeleteBucket's not-empty guard reads a figure some declared actor reports, not an object store no
  component describes.
- CreateBucket refuses an empty name, one longer than the stated limit, and characters outside the
  stated set.
- Each gap has a scenario that runs red before the change and green after; check:state stays green
  (added fields Optional, no added invariant).
