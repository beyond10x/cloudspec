---
format: aep.planning-md/3
id: story:blocks-follow-the-design
kind: story
status: draft
title: blocks/ declares what the design and the CLI format promise
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:building-blocks`: `blocks/` declares what the design documents and the CLI's architecture format already promise.

## Context

- `review-result:design-review-blocks-1` (ESS hardening technique 8, 2026-11-28) found 59 mismatches between `blocks/` and `docs/layers.md`, `docs/platform-ports.md` and `docs/boundary.md`: missing 35, contradicts 11, stale mapping 2, spec-only 2, unclear 9. One is a blocker: `DefineWorkload` refuses `package_kind: Agent` as a spec kind (`blocks/5-workloads/workloads.yaml:1877`), while `agent` is cloudspec's own workload kind.
- The CLI's format grew ahead of the blocks: `crates/cloudspec/format/table.yaml` marks many fields "not in blocks/" and keeps values blocks/ lacks under `extra`.
- The layer refactor (unit/layers-clean) is a separate change; this story starts after it.

## Acceptance

- The blocker is fixed first: `DefineWorkload` accepts an agent workload with its agent document and runtime role, and its runtime comes from a binding of the role `agent-runtime` (finding 14).
- Every `contradicts` finding is resolved, in the spec or by a design change recorded in the design document, each named in the commit body.
- Every `missing` finding that the CLI already implements gets a block declaration, and `crates/cloudspec/format/table.yaml` cites it; the table's `extra` lists and "not in blocks/" notes shrink by that count.
- Each `unclear` finding is answered in the design document, or listed with its question for the owner.
- `spec-only` and orphan declarations are removed or justified in the design document.
- A second design review round records its result as `review-result:design-review-blocks-2`, with fewer findings and no blocker.
