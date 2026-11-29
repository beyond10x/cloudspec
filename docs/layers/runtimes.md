# 10. Runtimes and bindings

- **10 runtimes**: the runtimes, the roles and workload ports each serves, and the engines it can
  bind per contract (`epic:runtimes`); per deployment, the binding of each role, workload port and
  contract need to a runtime, service or engine, and of each session port to a transport;
  admission (§ Contract needs, § 5 Workload ports).

## Bindings in the check

`cloudspec check [--json] [--strict] [--load <profile>] --binding <file> <architecture>...`
checks each architecture against one binding (layer 10) as well, and runs eight rules that read
it (`crates/cloudspec/src/arch/binding.rs`). Without `--binding` they do not run: the report of an
architecture lists them in `not_run` (`["binding_unknown_part", "certificate_missing",
"program_command_empty", "program_environment_name", "program_file_relative",
"program_given_twice", "program_part_kind", "session_without_channel"]`) and their counts in
`kpis` stay 0; with it the report names the binding in `binding` and has no `not_run`. A binding
that cannot be read, is not YAML or is not a mapping gives each file the error object, with
`binding`. Admission has no code of its own for these rules in this repository; the checker's are
the one implementation.

The binding fields these rules read:

| field | what | example |
|---|---|---|
| `sessions` | the transport of each session port: `[{part, port, transport, codecs?}]`; `transport` a name or a list joined by `+`; `codecs` the codecs the bound runtime or edge serves on it | `{part: agent, port: call, transport: [sip, rtp], codecs: [pcmu]}` |
| `certificates` | the entry-point certificate of each public endpoint: `{<endpoint part>: <certificate>}`, `entry-point` or a certificate name; `entry-point`: the edge issues one for the endpoint; for one deployment, beside the endpoint's own `certificate` in the architecture (§ Endpoints below HTTP), which an architecture names once for every deployment | `{edge: entry-point}` |
| `grants.host_network`, `image_build.images`, `local_images` | the parts they name (§ Hosts, § Image build, § 5 Frontends) | |
| `programs` | the program of each process or snippet the architecture names none for: `{<part>: {command, environment?, environment_files?}}` (`docs/layers/hosts.md` § Programs) | `{pool: {command: [/usr/bin/true]}}` |

A session port of the architecture may name `controls` (the control commands it handles) and
`codecs` (the codecs it accepts). The transports a binding may pick, with the session blocks of
layer 0 each carries and its control commands (§ 0 Media sessions):

| transport | carries | control commands |
|---|---|---|
| `sip+rtp` (`[sip, rtp]`) | `media_session` | `digits`, `hang_up`, `hold`, `transfer` |
| `media_bridge` | `media_session` | `digits`, `hang_up`, `hold`, `transfer` |
| `websocket` | `text_session` | `leave` |
| `http`, `grpc` | `request_session` | none |

| rule | what it refuses | it names |
|---|---|---|
| `session_without_channel` | a required in `session` port of a deployed workload with no `sessions` entry, an entry with no transport or with one not in the table, a transport that does not carry the port's session block (a contract of the table's `carries` column), lacks a control command of `controls`, or serves none of the port's `codecs` (no common entry with the entry's `codecs`). A session port on a service contract (not a session block) names no session block yet, so every transport carries it | the part, the port, the contract, the transport and each thing it lacks |
| `certificate_missing` | a required in `public_channel` port of a deployed workload reached by a public endpoint (a link to the part from a part of `kind: endpoint` with `visibility: public`, with no `to_port` or the port's name) whose own `certificate` and whose `certificates` entry in the binding are both missing or empty. An endpoint of `layer: l4` forwards packets and terminates no TLS, so it needs none | the part, the port and the endpoint |
| `binding_unknown_part` | a part the binding names that the architecture lacks (`sessions[].part`, a key of `certificates`, `image_build.images`, `local_images` or `programs`, an entry of `grants.host_network`), and a `sessions[].port` the part declares no contract port of | the part as the binding names it; the port on a session entry |
| `program_part_kind` | a program for a part that is no process or snippet, or for an external part; environment files for a snippet | the part and its kind |
| `program_command_empty` | a program with no command, or one that is no non-empty list of words with a non-empty first word | the part |
| `program_file_relative` | an environment file of a program that is no absolute path, nor one under `${home}/` or `${runtime_dir}/` of a process run as `deployer` | the part and the path |
| `program_environment_name` | an `environment` of a program that is no map, a variable name outside the POSIX form `[A-Z_][A-Z0-9_]*`, or a value that is no literal string | the part and the name |
| `program_given_twice` | a `command` or `environment_files` the part names and the binding's program gives too, or a variable of `environment` the part sets as well | the part and the field or the variable |

With `--batch` a binding is read beside each architecture, never one for every entry: generated
architectures differ in their parts, so one binding would name parts most of them lack. `cloudspec
check --json [--strict] --batch --binding-beside <path>...` checks `<dir>/<name>.yaml` with
`<dir>/<name>.binding.yaml` when that file exists, the naming rule of § Layout, and without a
binding (and with `not_run`) when it does not. Each entry is the object the single run prints for
that path with that binding or without one. `--binding` with `--batch`, and `--binding-beside`
without it, are usage errors (exit 2).
