# Getting started

cloudspec has no release yet. You build the `cloudspec` command from the repository and run it
on the example architectures under `architectures/`.

## Build the command

You need git and a Rust toolchain installed with rustup. The repository pins its rustc in
`rust-toolchain.toml`, and rustup installs that version the first time you build.

```console
git clone https://github.com/beyond10x/cloudspec
cd cloudspec
cargo build -p cloudspec
```

The binary is `target/debug/cloudspec`. Every example on this site runs it through cargo instead,
`cargo run -p cloudspec -- <command>`, which builds it first when a source changed.

## Check an architecture

An architecture is a YAML document of the format `cloudspec-architecture/2`. Its parts are
building blocks (a scope, workloads, volumes, actors), each named by its `kind` alone (`kind:
service`, `kind: volume`, `kind: human`), and its links say what one part calls on another.
`architectures/minimal.yaml` is the smallest valid one: a scope that holds one service workload
with a volume per instance, reached by a customer from outside.

```console
cargo run -p cloudspec -- check architectures/minimal.yaml
```

```text
architectures/minimal.yaml: valid
architectures/minimal.yaml: not run without --binding: binding_address_form, binding_unknown_part, certificate_missing, program_command_empty, program_environment_name, program_file_relative, program_given_twice, program_part_kind, runtime_digest_missing, session_without_channel
```

Ten rules read a binding, the deployment-specific file beside an architecture; they run only
when `--binding <file>` names one.

Each file under `architectures/broken/` is that example with one rule broken. The check names the
part, the rule and what is wrong, and exits 1:

```console
cargo run -p cloudspec -- check architectures/broken/unknown_block.yaml
```

```text
architectures/broken/unknown_block.yaml: relay [unknown_block]: parts.relay.kind: relay is no kind of the format, so the part has no block
architectures/broken/unknown_block.yaml: not run without --binding: binding_address_form, binding_unknown_part, certificate_missing, program_command_empty, program_environment_name, program_file_relative, program_given_twice, program_part_kind, runtime_digest_missing, session_without_channel
```

`--json` prints one object per file, with each violation and a count per rule. The rules are
listed in [Commands](cli.md#rules-of-the-check), and the format they check is
[The architecture format](layers.md).

## Generate Kubernetes manifests

`generate kubernetes` writes one manifest per object into a directory, and the coverage report
beside it: every object of the input, mapped, mapped with loss, or refused by rule.

```console
cargo run -p cloudspec -- generate kubernetes --from architectures/minimal.yaml --out manifests
kubectl apply -f manifests
```

The run checks the architecture first and the manifests it wrote last, and prints that second
check's report. `manifests.coverage.json` lies beside the directory, never inside it, so `kubectl
apply -f manifests` applies the whole directory.

## Translate Kubernetes manifests into an architecture

The other way round: a directory of rendered manifests, such as a Helm chart rendered with its
values (`helm template`), becomes an architecture and its coverage report.

```console
cargo run -p cloudspec -- translate kubernetes --from fixtures/kubernetes-in/shop --out shop.yaml
```

## Simulate a load

`simulate` runs an architecture under a load profile with a seed and prints one line of JSON:
throughput, latency percentiles, failure rate and saturation, for the whole architecture, per
part and per journey. The same seed gives the same bytes.

```console
cargo run -p cloudspec -- simulate --load architectures/journeys.load.yaml --seed 1 \
  architectures/journeys.yaml
```

## Draw an architecture

`render html` writes one self-contained HTML page: a band per layer, the parts with their ports
and the links between them.

```console
cargo run -p cloudspec -- render html --from architectures/minimal.yaml --out minimal.html
```

On the documentation site, that page for `architectures/minimal.yaml` follows, drawn with
`--embeddable`: in a frame it takes the width of the page and shows whole. The site's page
Architectures draws every hand-written architecture the same way.

<iframe src="/cloudspec/architectures/minimal" title="architectures/minimal.yaml, drawn by cloudspec render html" loading="lazy" scrolling="no" style="display: block; width: 100%; height: 640px; border: 0;"></iframe>

## Next

- [Commands](cli.md): every command, its options and its exit codes.
- [The architecture format](layers.md): the layers of building blocks and every field of an
  architecture.
- [Examples](examples.md): the hand-written architectures and what each one shows.
