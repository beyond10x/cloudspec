---
format: aep.planning-md/3
id: story:checker-json
kind: story
status: implemented
title: 'cloudspec check --json: parts, links, border, in and per, one broken architecture per rule'
relations:
- serves: vision:cloudspec
- decomposes: epic:service-contracts
- depends_on: story:blocks-skeleton
- informed_by: epic:simulation-and-search
scope:
- confidence: inferred
  path: .config/nextest.toml
- confidence: inferred
  path: Cargo.lock
- confidence: inferred
  path: Cargo.toml
- confidence: inferred
  path: Taskfile.yml
- confidence: inferred
  path: architectures
- confidence: inferred
  path: crates/cloudspec
- confidence: inferred
  path: rust-toolchain.toml
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T08:52:30Z", actor: "human:operator", revision: 4}
- {from: "proposed", to: "active", at: "2026-11-28T09:19:54Z", actor: "human:operator", revision: 5}
- {from: "active", to: "implemented", at: "2026-11-28T09:56:26Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:service-contracts`: the first form of "the architecture format of cloudspec and
its check" that `epic:simulation-and-search` names, enough for metaspec to draw a composed document
and show its violations. `story:architecture-format-constructs` adds the deployable constructs on
top.

## Context

- metaspec reads a composed document by `parts`, `links`, `border` and containment, and a check by
  the checker's JSON (`docs/layers.md` § Layout). The reference is `orgspec check --json`: an array,
  one object per file, with `valid`, `violations` (`{rule, gate, message, subject}`) and `kpis`, the
  count per rule; `subject` is a part name or a link `from->to:carries`.
- cloudspec uses both containment fields: `in` (a part inside another) and `per` (one copy per
  instance of another part).

## Scope

- A Rust workspace: `Cargo.toml`, `rust-toolchain.toml`, `.config/nextest.toml` (a test is killed at
  60 s), `crates/cloudspec/` with one integration-test binary (`tests/main.rs` with modules). No
  Python.
- `cloudspec check [--json] <architecture>...`: reads `cloudspec-architecture/1`; reads the block
  names and each contract's operations from `blocks/` once per run; exit 0 when valid, 1 when a
  gate counts a violation; an unreadable file gives `{file, valid: false, error}`.
- First rules, each a gate: `unknown_block`, `unknown_link_parts`, `unknown_carries` (a link
  carries neither a protocol block nor an operation of its target's contract), `unknown_container`
  (`in` or `per` names no part), `border_without_part`, `link_declared_twice`.
- `architectures/minimal.yaml`: a valid example of the blocks that exist; `architectures/broken/<rule_id>.yaml`,
  one per rule, valid except for that rule.
- `Taskfile.yml`: `check:rust`, `test` (cargo-nextest; prints its ten slowest tests) and
  `check:broken` in `task check`. Builds and tests through `slot`; no test over 60 s, the test step
  within 120 s, a pool job over 10 minutes is killed.
- Not here: a CI workflow (planned separately in `AGENTS.md`), any construct of
  `story:architecture-format-constructs`.

## Acceptance

- Given `architectures/minimal.yaml`, `cloudspec check --json` prints one object with
  `"valid": true`, no violations and a count of 0 for every rule, and exits 0.
- Given each `architectures/broken/<rule_id>.yaml`, `cloudspec check --json` prints
  `"valid": false` with violations of that rule only, each with a `subject` that names the part or
  the link `from->to:carries`, and exits 1.
- Given a file that is not YAML, the object is `{file, valid: false, error}` and the exit code is 1.
- Given the test step, no test runs over 60 s and the step ends within 120 s.

## Consumer defects (relayed 2026-11-28)

A consumer's hand-written architecture passed `generate kubernetes` with `valid: true` while it
held: a link to an undeclared part; a link protocol outside any list (`carrier-pigeon`, `unix`,
`rsync`); unknown fields (`placement` on a scope, `run_as` on a workload, `shape` on a service).
There is no architecture check command at `0b1cd02`: only `check kubernetes`.

- Add rules `unknown_field` (a field no block of the part's kind declares, named with its path) and
  `unknown_protocol` (a link protocol outside `LinkProtocol` in `blocks/9-composition/`).
- `generate`, `render` and `translate` run the check on their architecture and refuse on a
  violation, so no command reports `valid: true` for such a file.
- Acceptance adds: each of the three defect files gives `"valid": false` with its rule and exit 1.
- The layout above predates `docs/layers.md`; fixtures go under `fixtures/cloudspec/broken/`.
