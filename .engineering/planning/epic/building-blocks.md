---
format: aep.planning-md/3
id: epic:building-blocks
kind: epic
status: draft
title: 'Building blocks: the ESS system cloud, with the blocks moved from weft'
relations:
- serves: vision:cloudspec
- depends_on: epic:protocols
- informed_by: epic:service-contracts
revision: 4
---
## Outcome

The building blocks of a cloud architecture exist as the ESS system `cloud` in `blocks/`, in
layers, validated by `ess specify validate --path blocks --strict-requires` and held by a layer
check. The blocks weft defines today are moved here without tenancy, and weft validates with them.
Serves objective 1 of `vision:cloudspec`.

## Scope

- The ESS system `cloud`: the 10 weft domains that move whole and the cloudspec parts of the 8
  that split (`docs/boundary.md` § Domains), each block naming its weft source. They fill layers
  2-13 of `docs/layers.md`; layers 0 and 1, the system files and `shared` come from
  `epic:protocols` and `epic:service-contracts`.
- The tenancy cut, decision D1 (`docs/boundary.md` § Proposed cut; default A, a `scope` block at
  layer 3): every relation and guard of C1 (44 entities in 13 domains) rewritten against it; C2
  (tenant clusters under formations and scheduling) and C3 (access mode) resolved.
- The layers of `docs/layers.md` and a layer check (POSIX sh or Rust) with negative fixtures, in
  `task check`.
- Workload ports in layer 5 (`docs/layers.md` § 5 Workload ports): a workload declares in and out
  ports by kind, contract and version, never a transport (`story:workload-ports`).
- The actor set of cloudspec (`docs/boundary.md` row 23).
- The binding-by-binding decision on `weft:ess/components.yaml` (57 bindings): which move with a
  block.
- The interim for weft, decision D2 (default A: vendored, renamed copy with a digest lock and a
  check), and the ESS stories for gaps E1-E3 and E5.

## Out of Scope

- weft's own changes (its runtime records, the product domains of the multi-tenant example it
  runs, its lock file and check): weft's plan.
- KPIs (`epic:kpis`), the simulator (`epic:simulation-and-search`), ports (`epic:realization`),
  the translation records of `deployments` and every translator (`epic:translation`), the
  in-memory runtime (`epic:memory-runtime`).

## Acceptance

- `ess specify validate --path blocks --strict-requires` exits 0 on the `cloud` system.
- The layer check exits 0 on `blocks/` and non-zero on each negative fixture.
- `grep -rn 'account\|tenant' blocks/` names no field, entity or guard (comments citing weft
  excepted).
- weft's specification validates with the blocks taken through the interim of D2, and weft's
  gate fails when the vendored copy differs from the lock.
- Each of E1-E3 and E5 is filed in ESS's planning store, and its id is named in
  `docs/boundary.md`.

## Ambiguities

- D1 (tenancy cut) and D2 (interim): requires-stakeholder-input; defaults named in
  `docs/boundary.md`.
- Which of weft's 57 bindings move: inferable per binding from the domain it reads and the
  command it invokes (`weft:ess/components.yaml:1102`).
