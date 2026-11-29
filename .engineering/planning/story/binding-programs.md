---
format: aep.planning-md/3
id: story:binding-programs
kind: story
status: implemented
title: A binding gives a process part its program
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T03:27:26Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T03:27:26Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T03:27:26Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A deployment binding gives a process part its program, so an architecture that names no program can
run: `cloudspec generate weft --binding <file>` writes process parts with `command` and
`environment_files` taken from the binding, and the coverage names the binding as their source.

## Acceptance

- The binding format gains a target-neutral section `programs:`, a map from a part name to
  `{command: [<argv>...], environment_files?: [<absolute path>...]}`. The check (`--binding`) refuses
  by name: a program for a part the architecture does not have, a program for a part that is not a
  process or snippet, an empty command, a relative environment file path, and a program given both in
  the architecture and in the binding.
- `generate weft --binding` applies it: each named process part carries the binding's `command` and
  `environment_files`; the coverage lists each field with source `binding`. Without a program a
  process part with no `command` is still refused (`weft_process_command`).
- `generate systemd --binding` applies the same section (`ExecStart=`, `EnvironmentFile=`).
- An example binding beside `architectures/model-gateway-host.yaml` exists only as a test fixture
  under `fixtures/`, with placeholder programs (`/usr/bin/true`-like argv, no product name); with it,
  `generate weft` on the host variant exits 0 and the golden submission is committed.
- `docs/cli.md` and the hosts page describe the section.
