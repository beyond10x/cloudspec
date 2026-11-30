---
format: aep.planning-md/3
id: story:ess-events-several-consumers
kind: story
status: implemented
title: An ess runtime delivers its events to several consumers beside it
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T04:55:13Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T04:55:14Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T04:55:14Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

An ess runtime delivers its events to more than one part beside it, each consumer with its own
event list and its own delivery position, so one pod can hold the runtime, an adapter and another
companion that each receive events.

Found 2026-11-30 by the dialer adopter of `story:ess-runtime-companion`: one pod holds the runtime
and an adapter beside it, and the binding's `events` names a single consumer.

## Acceptance

- The binding's `ess_runtime.<part>.events` takes, besides today's single form, a list of
  consumers, each `{to: {part, port, path?}, events: [<qualified name>] | "*", timeout_ms?}`; the
  single form keeps its meaning and its environment unchanged.
- The `ess_runtime` contract states that each consumer is delivered to on its own: its own commit
  order per component, its own retry and its own position, so a consumer that fails holds back
  only its own delivery; at least once per consumer.
- The Deployment carries, for the list form, `CLOUDSPEC_ESS_EVENTS_CONSUMERS` (the consumer names
  joined by commas) and per consumer `CLOUDSPEC_ESS_EVENTS_<NAME>_URL`, `_EVENTS` and, when given,
  `_TIMEOUT_MS`, where NAME is the consumer part name upper-cased with `-` as `_`; it never
  writes the single form and the list form together. Each consumer is checked as the single form is today
  (beside that runtime, a loopback port it serves, a non-empty list of published names, timeout
  1-30000, durable state), and two consumers on the same part are refused (their NAME would be one), as are two part names
  that give the same NAME.
- Goldens of an architecture with two consumers show the environment; a test fails when one
  consumer is dropped.
- The form is the one the runtime agreed on 2026-11-30 (it reads both forms and refuses both
  set at once); documented beside the single form.
