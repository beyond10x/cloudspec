---
format: aep.planning-md/3
id: story:service-shapes-and-release-hooks
kind: story
status: draft
title: Job and scheduled shapes for services; release hooks
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 2
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A consumer mapped a rendered production stack (518 objects, 342 of them custom resources) into cloudspec on 2026-11-28 and found generic-block gaps. The owner's rule: the lower layers are vendor-free; a Kubernetes or vendor kind is only translator input or a binding. Design agreed with the consumer on 2026-11-28. Fixtures are synthetic and neutral; the consumer keeps its real render as a private acceptance test.
- Gap G5: one-shot jobs (three are release hooks: before, after, on failure) and cron schedules of a service package. `translation/accepts.yaml` refuses job and scheduled outside agents today. Release hooks are named `release_hooks`, not release steps: Release and ReleaseStep are the runtime's records (decision D7).

## Acceptance

- A service workload accepts `shape: job` and `shape: scheduled` with `schedule` (cron); the check refuses a scheduled shape without a cron schedule.
- An architecture accepts `release_hooks: [{part, when: before | after | on_failure | test, order}]`; the check refuses a hook naming no part or a part that is not a job.
- `generate kubernetes` writes a Job and a CronJob, and lists hooks with their order in coverage; golden files.
