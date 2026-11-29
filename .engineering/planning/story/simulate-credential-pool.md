---
format: aep.planning-md/3
id: story:simulate-credential-pool
kind: story
status: draft
title: simulate answers how efficient a credential pool is
relations:
- serves: vision:cloudspec
- depends_on: story:credential-pool
revision: 1
---
## Outcome

`cloudspec simulate` answers how efficient a credential pool is: for a load of agent sessions and a
set of credentials with quota windows, how long requests wait, how many are refused, and how much of
the bought quota is used.

## Acceptance

- A member of a credential pool is simulated with its quota window (tokens and invocations per
  window, the window's length and reset) and its concurrent limit; a session's requests stick to
  their member as the selection rule says, and move when the member reaches its limit.
- A load profile states sessions (arrival, length, requests per minute, tokens per request).
- New KPIs, each with a direction: hold time p50/p99, refusals by name, quota used per member and
  in total, sessions moved per hour, members idle while others hold.
- An experiment varies the number of members and the selection rule (`{value, vary}`) and reports
  the KPIs per variant; one fixture compares least-sessions against rank-by-quota for 3 and 5
  members.
- The test step stays within its budget (60 s per test, 120 s per step).
