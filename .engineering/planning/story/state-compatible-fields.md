---
format: aep.planning-md/3
id: story:state-compatible-fields
kind: story
status: implemented
title: Every field added since the first consumer's pin reads rows stored before it
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T14:26:07Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T14:26:07Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T14:26:07Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Every field and invariant cloudspec added to an entity reads old rows: a runtime that stored state
under an earlier pin starts on it after the next pin, with no empty-state rebuild and no lost
secret values. The rule of story:control-plane-state ("an added field is Optional or has a default
and reads as absent on old rows") holds for the blocks themselves.

Found 2026-11-29 by the runtime team on pin 7cc0c24: `cloud.scope.Scope.platform` is required with
no default, so every state file written before it is refused; `LogStream`'s new invariant
`defined(path)` makes `CloseInstanceLogStreams` retry forever on old rows with no path.

## Acceptance

- List every entity field and invariant added or narrowed between 74a1185 and main (`git diff` of
  blocks/, or the spec diff with `--compatibility`), with the verdict for each: reads old rows or
  not. Known: Scope.platform; LogStream.path invariant; MetricSeries path invariant; Member.counted;
  Session.attempts, Session.rebinds; any other required field of pool-kpis, obs-02 or tiers.
- Each that does not read old rows is fixed: Optional with absent read as the old meaning (Scope
  platform absent = false; counted absent = true; attempts and rebinds absent = 0), or a default
  where ESS has one; an invariant that refuses old rows becomes a rule on the command input instead
  (the opener must give a path; a row without one is closed normally).
- Scenarios: an arranged old row (no new field) answers every command as before; the guards that
  read the field treat absent as its old meaning.
- A test pins it: the compatibility diff between the previous pin and the tree classes every
  entity change as compatible (or lists an acknowledged break, none expected).
- The old meaning of each field is written in its summary.
