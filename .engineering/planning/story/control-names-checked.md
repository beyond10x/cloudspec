---
format: aep.planning-md/3
id: story:control-names-checked
kind: story
status: implemented
title: A control name outside its session block is refused, and one list of controls feeds code, format and docs
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T13:30:39Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T13:30:40Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T13:30:40Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A session port that names a control command no session block declares is refused by the
architecture check alone, and the control names live in one list that the binding check, the
format table and the docs all read, so a name cannot be added in one place and missed in another.

Follows story session-controls-complete (merged e0453f1), whose unit left both open.

## Acceptance

- `cloudspec check` (without `--binding`) refuses a `controls` entry outside the controls of the
  port's session block by name (proposal: `session_control_unknown`), naming the block's controls;
  a port on a service contract with no `over` is checked against the union of the blocks.
- One list per session block holds its control names; `TRANSPORTS` in the binding check draws from
  it; a test fails when the format table note or `docs/layers/runtimes.md` /
  `docs/layers/workload-ports.md` list other names than the code.
- An `over` on a port that is not a session port is refused by name (proposal:
  `session_block_not_session_port`).
- Each new refusal has a broken architecture under `architectures/broken/`, a row in `docs/cli.md`
  and a KPI row, like the refusals of session-controls-complete.
