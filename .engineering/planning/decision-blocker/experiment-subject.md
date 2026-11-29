---
format: aep.planning-md/3
id: decision-blocker:experiment-subject
kind: decision-blocker
status: open
title: Nobody has decided what a fault experiment against a running deployment belongs to, or whether its record outlives it
relations:
- blocks: epic:resilience-and-networking
revision: 1
---
## Question

What does a fault experiment against a running deployment belong to, and does its record outlive
it?

The epic asks for an experiment (layer 12 `experiment`) that injects named faults into a running
deployment, with a steady-state hypothesis, a blast-radius bound and an abort condition. What
exists:

- No block of layer 12 exists in `blocks/` (the stack row of `docs/layers.md` names `kpi` and
  `experiment`; `review-result:design-review-blocks-1` notes both missing).
- What is deployed is named in layer 9 by a revision and an environment
  (`blocks/9-composition/architecture.yaml`, `cloud.architecture.FormationRevision`,
  `cloud.architecture.Environment`, tied to a workload by `cloud.architecture.ComponentWorkload`)
  and in layer 11 by a plan (`blocks/11-translation/deployments.yaml`, `cloud.deployments.Plan`).
  No release entity exists.

Relations nobody has decided:

| relation | open |
|---|---|
| Experiment -> what it runs against | a formation revision in an environment (layer 9), or a deployment plan (layer 11); one experiment run against one of them, or a definition run against many |
| Experiment run -> its record | the record of a run (held, refuted, aborted) owned by the experiment, or by the environment it ran in; whether it outlives the revision it ran against |

## Options

- A (default): an experiment definition references a formation (layer 9) and is run many times;
  each run is a record owned by the experiment that references the revision and the environment
  it ran against and outlives both (a past result stays readable).
- B: an experiment references one deployment plan (layer 11) and is run once; its record is the
  experiment itself and is retired with the plan.

## What it blocks

The entity `experiment` of layer 12 and running an experiment against a live deployment. Not
behind it: the experiment document and its value types, its check, and its faults in
`cloudspec simulate` and in the specification explorer (`story:fault-experiments`,
`story:failure-domain-faults`, `story:explorer-faults`), which read an architecture and name parts
by name, as a load profile does.
