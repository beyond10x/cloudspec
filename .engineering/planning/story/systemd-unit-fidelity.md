---
format: aep.planning-md/3
id: story:systemd-unit-fidelity
kind: story
status: implemented
title: systemd units a host daemon can run with
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T10:45:43Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T10:45:44Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T11:22:16Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: systemd units a host daemon can run with, compared against a consumer's hand-written units.

## Context

- A host-daemon consumer generated its units with `generate systemd` at fdcf7e8 and compared them with its own on 2026-11-28. Two are defects: `${home}` in `command` is written as `$${home}` (systemd refuses the unit), and `${home}` in an `environment` value is not mapped. Claims became cgroup ceilings, which for a daemon that runs work for others as its children caps all of that work.
- Settings that have no construct yet are passed through by the binding, never by the architecture (the lower layers stay vendor-free), and listed in coverage as unmodelled.

## Acceptance

- `${runtime_dir}` and `${home}` map to `%t` and `%h` wherever they appear: `command` (any argument, including the program), `environment` values, paths. An unquoted `${…}` in a YAML flow sequence gets an error that says to quote it.
- `claims` give no cgroup ceiling in systemd (mapped with loss, "claims are a reservation"). New workload fields: `limits: {cpu_millis?, memory_mib?, open_files?}` (ceilings: CPUQuota, MemoryMax, LimitNOFILE) and `priority: {cpu: background | normal | interactive}` (CPUWeight 20, 100, 1000).
- `stop: {grace: <duration>, kill: main | group | mixed}` (TimeoutStopSec, KillMode process, control-group, mixed); default kill `group`. `upgrade: {reload: {signal, new_pid?: false}}`: KillMode process only when `new_pid: true`.
- `run_as: {user: <name>}` gives a system unit with `User=`; `prestart: [{command, privileged?: false}]` gives `ExecStartPre=` (`+` when privileged).
- `per: <scope>` on a process gives a template unit `<name>@.service`, one instance per instance of that scope; `restart: {policy: always | on_failure | never, delay?, keep_down_on_exit?: [codes]}` gives Restart, RestartSec, RestartPreventExitStatus; `environment_files: [{path, optional?}]` gives `EnvironmentFile=` (`-` when optional).
- No `ReadWritePaths=` unless a protection setting is on.
- A binding may carry `systemd: {<unit>: {<section>: {<key>: <value>}}}`; the generator writes it and lists each key as unmodelled in coverage.
- The consumer's two units are reproduced from a neutral fixture, and `systemd-analyze verify` accepts them where the tool runs.
