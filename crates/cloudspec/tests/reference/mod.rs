//! `cloudspec reference` on the small system of `fixtures/reference/`: one page per layer and an
//! index, each block with its entities, lifecycles, commands, events, types, views and kinds, each
//! contract with every field its document declares (operations, refusals, guarantees, KPIs, and the
//! probes, trusted caller, event delivery and durable state it states);
//! the pages are the golden bytes; a kind with no home and a domain outside a numbered directory
//! are refused by name.

use std::path::{Path, PathBuf};

use super::{cloudspec, files, fixtures, scratch};

mod bounded;

/// The arguments of a run on the fixture, with the blocks directory and format table given.
fn args(blocks: &Path, format: &Path, out: &Path) -> Vec<String> {
    let f = |p: &Path| p.to_string_lossy().into_owned();
    let dir = fixtures().join("reference");
    vec![
        "reference".into(),
        "--ir".into(),
        f(&dir.join("ir.json")),
        "--blocks".into(),
        f(blocks),
        "--contracts".into(),
        f(&dir.join("contracts")),
        "--format".into(),
        f(format),
        "--out".into(),
        f(out),
        "--source-base".into(),
        "https://example.org/demo/tree/main/".into(),
    ]
}

/// The pages of a run on the fixture as it is.
fn pages(name: &str) -> PathBuf {
    let dir = fixtures().join("reference");
    let out = scratch(name).join("out");
    let a = args(&dir.join("blocks"), &dir.join("format.json"), &out);
    let a: Vec<&str> = a.iter().map(String::as_str).collect();
    let run = cloudspec(&a);
    assert!(
        run.status.success(),
        "cloudspec reference failed:\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    out
}

fn page(dir: &Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The table row of a page that starts with the given cell.
fn row<'a>(page: &'a str, first: &str) -> &'a str {
    let start = format!("| {first} |");
    page.lines()
        .find(|l| l.starts_with(&start))
        .unwrap_or_else(|| panic!("no row {start}"))
}

#[test]
fn every_layer_has_a_page_and_every_block_and_contract_an_entry() {
    let out = pages("layers");
    let names: Vec<String> = files(&out).into_keys().collect();
    assert_eq!(
        names,
        [
            "0-base.md",
            "1-contracts.md",
            "13-actors.md",
            "2-pools.md",
            "index.md"
        ]
    );
    let pools = page(&out, "2-pools.md");
    assert!(pools.contains("\nslug: \"/blocks/2-pools\"\n"), "{pools}");
    assert!(pools.contains("\n# 2. Pools blocks\n"), "{pools}");
    assert!(pools.contains("\n## Pools\n"), "{pools}");
    assert!(pools.contains("Node pools: machines of one processor kind that a scope may lease."));
    assert!(pools.contains(
        "[`blocks/2-pools/pools.yaml`](https://example.org/demo/tree/main/blocks/2-pools/pools.yaml)"
    ));
    assert!(page(&out, "0-base.md").contains("\n## Shared\n"));
    assert!(page(&out, "13-actors.md").contains("\n## Actors\n"));
    assert!(page(&out, "1-contracts.md").contains("\n## `queue`\n"));
}

#[test]
fn an_entity_lists_its_fields_with_types_its_states_and_its_moves() {
    let pools = page(&pages("entity"), "2-pools.md");
    assert!(pools.contains("\n#### `pools.Pool`\n\nA pool of nodes of one processor kind.\n"));
    assert!(
        pools.contains(
            "\n\nFields: `pool_id: shared.PoolId` (identity), `name: string`, `arch: Arch`, \
             `zones: [string]`, `lease: Lease?`.\n\n"
        ),
        "every field with its type, the identity first and marked, a type of the block's own \
         domain without it: {pools}"
    );
    assert!(row(&pools, "`Active` (initial)").starts_with("| `Active` (initial) |"));
    assert!(row(&pools, "`Retired` (terminal)").starts_with("| `Retired` (terminal) |"));
    assert!(
        pools.contains("\n\nMoves: `retire` from `Active` to `Retired`.\n\n"),
        "{pools}"
    );
}

#[test]
fn a_command_names_its_actors_its_input_and_each_outcome() {
    let pools = page(&pages("command"), "2-pools.md");
    assert_eq!(
        row(&pools, "`CreatePool`"),
        "| `CreatePool` | Create a pool | Operator | `name: string`, `arch: Arch`, `zones: [string]` | \
         `name-taken`: refused, `NameTaken`; `created`: emits `PoolCreated` |"
    );
    assert_eq!(
        row(&pools, "`RetirePool`"),
        "| `RetirePool` | Retire a pool | Operator | `pool_id: shared.PoolId` | \
         `no-such-pool`: refused, `NotFound`; `retired`: emits `PoolRetired` |"
    );
}

#[test]
fn events_types_and_views_are_listed_and_a_state_type_is_left_to_its_lifecycle() {
    let pools = page(&pages("events"), "2-pools.md");
    assert_eq!(
        row(&pools, "`PoolCreated`"),
        "| `PoolCreated` | `pool_id: shared.PoolId`, `name: string` |"
    );
    assert_eq!(row(&pools, "`Arch`"), "| `Arch` | enum: `Amd64`, `Arm64` |");
    assert_eq!(
        row(&pools, "`Lease`"),
        "| `Lease` | struct: `max_hours: integer`, `renew: boolean?` |"
    );
    assert!(!pools.contains("| `pools.Pool.State` |"), "{pools}");
    assert!(!pools.contains("| `Pool.State` |"), "{pools}");
    assert_eq!(row(&pools, "`Pools`"), "| `Pools` | Every pool. |");
    let shared = page(&pages("shared"), "0-base.md");
    assert_eq!(row(&shared, "`PoolId`"), "| `PoolId` | newtype of `uuid` |");
}

#[test]
fn the_kinds_of_a_block_come_from_the_format_table_with_their_fields() {
    let out = pages("kinds");
    let pools = page(&out, "2-pools.md");
    assert_eq!(
        row(&pools, "`node_pool`"),
        "| `node_pool` | a pool of the target; a scope names it by placement.pool |"
    );
    assert_eq!(
        row(&pools, "`arch`"),
        "| `arch` | `node_pool` | `Pool.arch` | values `amd64`, `arm64`; the \
         processor of every node \\| one of two |",
        "the kinds come before the entities; a field of the block's own domain is named \
         without the domain, which the entry names above"
    );
    assert!(
        pools.contains(
            "| `lease` | `node_pool` | not in blocks/ | {max_hours: &lt;n&gt;}; not in blocks/ |"
        ),
        "{pools}"
    );
    let actors = page(&out, "13-actors.md");
    assert_eq!(
        row(&actors, "`human`"),
        "| `human` | a person outside the architecture that calls in |"
    );
    assert_eq!(
        row(&actors, "Operator"),
        "| Operator | `operator` | `CreatePool`, `RetirePool`, `Pools` |"
    );
    let contracts = page(&out, "1-contracts.md");
    assert_eq!(
        row(&contracts, "`queue`"),
        "| `queue` | contract of layer 1; not in blocks/ |"
    );
    assert!(contracts
        .contains("| `retention` | `queue` | not in blocks/ | how long a message is kept |"));
}

#[test]
fn a_contract_lists_its_operations_guarantees_and_kpis() {
    let contracts = page(&pages("contract"), "1-contracts.md");
    assert!(contracts.contains(
        "Pack `core`, version 1, written as `cloudspec-contract/1` in [`contracts/core/queue.yaml`](https://example.org/demo/tree/main/contracts/core/queue.yaml).\n\nA queue hands each message to one of its consumers.\n"
    ));
    assert_eq!(
        row(&contracts, "`enqueue`"),
        "| `enqueue` | add a message |  | `enqueued` |"
    );
    assert_eq!(
        row(&contracts, "`receive`"),
        "| `receive` | take a message, invisible to others for a declared time | `empty` |  |"
    );
    assert_eq!(
        row(&contracts, "`delivery`"),
        "| `delivery` | `at_most_once`, `at_least_once` |"
    );
    assert_eq!(
        row(&contracts, "`queue.backlog_depth`"),
        "| `queue.backlog_depth` | `enqueue` | gauge | messages |"
    );
}

/// The Markdown of one contract's entry on a page: from its heading to the next contract's.
fn entry<'a>(page: &'a str, contract: &str) -> &'a str {
    let head = format!("\n## `{contract}`\n");
    let start = page
        .find(&head)
        .unwrap_or_else(|| panic!("no entry {contract}"));
    let rest = &page[start + head.len()..];
    let end = rest.find("\n## ").map_or(rest.len(), |e| e + 1);
    &rest[..end]
}

#[test]
fn a_contract_shows_its_probes_and_its_trusted_caller_and_one_without_them_nothing_extra() {
    let contracts = page(&pages("probes"), "1-contracts.md");
    let runner = entry(&contracts, "runner");
    assert!(
        runner.contains(
            "\n### Probes\n\nA player answers each check on its path without a caller.\n\n\
             | check | path |\n|---|---|\n\
             | `alive` | `/healthz` |\n\
             | `startup` | `/started` |\n"
        ),
        "every probe with its path, in the document's order: {runner}"
    );
    assert!(
        runner.contains(
            "\n### Trusted caller\n\nA player accepts every other call only from a trusted \
             caller, by this protocol; the binding names the caller header and the secret \
             header.\n\n| field | what |\n|---|---|\n"
        ),
        "{runner}"
    );
    assert_eq!(
        row(runner, "`caller`"),
        "| `caller` | required `subject`; optional `scope`, `level`. The caller header holds \
         one JSON object with subject and, when present, scope and level, for example \
         {\"subject\": \"demo.Clerk\", \"scope\": \"s-1\"}. |"
    );
    assert_eq!(
        row(runner, "`secret`"),
        "| `secret` | The secret header holds the shared key of the runner and its gateway. |"
    );
    assert_eq!(
        row(runner, "`refusal`"),
        "| `refusal` | status 401: A call without both headers is refused and changes nothing. |"
    );
    assert_eq!(
        row(runner, "`proxy`"),
        "| `proxy` | The gateway in front of the runner strips both headers from each client \
         request and sets them itself. |"
    );
    let queue = entry(&contracts, "queue");
    for absent in ["### Probes", "### Trusted caller", "| check | path |"] {
        assert!(
            !queue.contains(absent),
            "a contract without probes and trusted_caller shows no {absent}: {queue}"
        );
    }
}

#[test]
fn a_contract_shows_its_refusals_its_event_delivery_and_its_state() {
    let contracts = page(&pages("delivery"), "1-contracts.md");
    let runner = entry(&contracts, "runner");
    assert!(
        runner.contains("\n### Refusals\n\nThe refusals a player answers by name: `busy`.\n"),
        "{runner}"
    );
    assert!(
        runner.contains(
            "\n### Events\n\nA player delivers the events it publishes by this protocol; the \
             binding names the consumers and the events.\n\n| field | what |\n|---|---|\n\
             | `request` | The runner POSTs each event of a finished job to the URL of its \
             consumer. |\n"
        ),
        "the fields in the document's order: {runner}"
    );
    assert_eq!(
        row(runner, "`body`"),
        "| `body` | members `job`, `status`. The body is one JSON object with job and status, \
         for example {\"job\": \"j-1\", \"status\": \"done\"}. |"
    );
    assert_eq!(
        row(runner, "`state`"),
        "| `state` | Delivery needs the runner's state to be durable. |"
    );
    assert!(
        runner.contains(
            "\n### State\n\nA player keeps durable state by this protocol; the binding names \
             the state directory.\n\n| field | what |\n|---|---|\n\
             | `directory` | Given a state directory, the runner keeps its jobs there across a \
             restart. |\n\
             | `one_runtime` | One runner per directory; a second one started on it is refused. |\n\
             | `components` | Which jobs are durable is the runner's configuration. |\n"
        ),
        "{runner}"
    );
    let queue = entry(&contracts, "queue");
    for absent in ["### Events", "### State"] {
        assert!(
            !queue.contains(absent),
            "a contract without events and state shows no {absent}: {queue}"
        );
    }
}

/// The pages of a run whose contracts are the given directory, the rest the fixture's.
fn pages_of(name: &str, contracts: &Path) -> PathBuf {
    let dir = fixtures().join("reference");
    let out = scratch(name).join("out");
    let mut a = args(&dir.join("blocks"), &dir.join("format.json"), &out);
    let at = a.iter().position(|x| x == "--contracts").unwrap() + 1;
    a[at] = contracts.to_string_lossy().into_owned();
    let a: Vec<&str> = a.iter().map(String::as_str).collect();
    let run = cloudspec(&a);
    assert!(
        run.status.success(),
        "cloudspec reference failed:\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    out
}

/// Every scalar of a value, as text, at any depth.
fn leaves(v: &serde_norway::Value, out: &mut Vec<String>) {
    use serde_norway::Value as Y;
    match v {
        Y::String(s) => out.push(s.clone()),
        Y::Number(n) => out.push(n.to_string()),
        Y::Bool(b) => out.push(b.to_string()),
        Y::Sequence(xs) => xs.iter().for_each(|x| leaves(x, out)),
        Y::Mapping(m) => m.values().for_each(|x| leaves(x, out)),
        _ => {}
    }
}

/// Every top-level field of every contract document, in the fixture's contracts and in each pack
/// of `contracts/`, is on the page of its contract: a field that holds a map or a list under a
/// heading of its own name (`trusted_caller`: `### Trusted caller`), each key of a map as a code
/// span, and every value at any depth with its text, as prose or as code.
#[test]
fn every_field_of_every_contract_document_is_on_its_page() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut missing = Vec::new();
    for (name, dir) in [
        ("fixture", fixtures().join("reference/contracts")),
        ("packs", repo.join("contracts")),
    ] {
        let out = pages_of(name, &dir);
        let pages: Vec<String> = files(&out)
            .into_iter()
            .filter(|(f, _)| f.starts_with("1-contracts"))
            .map(|(_, b)| String::from_utf8(b).unwrap())
            .collect();
        let mut docs: Vec<PathBuf> = std::fs::read_dir(&dir)
            .unwrap()
            .flat_map(|p| std::fs::read_dir(p.unwrap().path()).unwrap())
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
            .collect();
        docs.sort();
        assert!(!docs.is_empty(), "no contract document under {dir:?}");
        for doc in &docs {
            let v: serde_norway::Value =
                serde_norway::from_str(&std::fs::read_to_string(doc).unwrap()).unwrap();
            let contract = v["contract"].as_str().unwrap();
            let head = format!("\n## `{contract}`\n");
            let entry: String = pages
                .iter()
                .filter(|p| p.contains(&head))
                .map(|p| entry(p, contract))
                .collect();
            assert!(!entry.is_empty(), "{contract}: no entry on any page");
            for (key, value) in v.as_mapping().unwrap() {
                let key = key.as_str().unwrap();
                let at = format!(
                    "{name}: {}: {key}",
                    doc.strip_prefix(&repo).unwrap_or(doc).display()
                );
                if value.is_mapping() || value.is_sequence() {
                    let words = key.replace('_', " ");
                    if !entry.lines().any(|l| {
                        l.strip_prefix("### ")
                            .is_some_and(|h| h.eq_ignore_ascii_case(&words))
                    }) {
                        missing.push(format!("{at}: no heading ### {words}"));
                    }
                }
                if let Some(m) = value.as_mapping() {
                    for k in m.keys().filter_map(|k| k.as_str()) {
                        if !entry.contains(&format!("`{k}`")) {
                            missing.push(format!("{at}: key {k} not named"));
                        }
                    }
                }
                let mut texts = Vec::new();
                leaves(value, &mut texts);
                for t in texts {
                    let prose = t
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                        .replace('|', "\\|")
                        .replace('<', "&lt;")
                        .replace('>', "&gt;");
                    let code = t.replace('|', "\\|");
                    if !entry.contains(&prose) && !entry.contains(&code) {
                        missing.push(format!("{at}: text {t:?} not shown"));
                    }
                }
            }
        }
    }
    assert!(
        missing.is_empty(),
        "declared fields missing from their pages:\n{}",
        missing.join("\n")
    );
}

#[test]
fn the_index_links_every_layer_block_and_kind() {
    let index = page(&pages("index"), "index.md");
    assert!(index.contains("\nslug: \"/blocks\"\n"), "{index}");
    assert_eq!(
        row(&index, "[0. Base blocks](0-base.md)"),
        "| [0. Base blocks](0-base.md) | [Shared](0-base.md#shared) |"
    );
    assert_eq!(
        row(&index, "[1. Contracts blocks](1-contracts.md)"),
        "| [1. Contracts blocks](1-contracts.md) | [`queue`](1-contracts.md#queue), \
         [`runner`](1-contracts.md#runner) |"
    );
    assert_eq!(
        row(&index, "[2. Pools blocks](2-pools.md)"),
        "| [2. Pools blocks](2-pools.md) | [Pools](2-pools.md#pools) |"
    );
    assert_eq!(
        row(&index, "`node_pool`"),
        "| `node_pool` | [Pools](2-pools.md#pools), layer 2 |"
    );
    assert_eq!(
        row(&index, "`queue`"),
        "| `queue` | [`queue`](1-contracts.md#queue), layer 1 |"
    );
    assert_eq!(
        row(&index, "`human`"),
        "| `human` | [Actors](13-actors.md#actors), layer 13 |"
    );
}

/// The pages are the golden files of `fixtures/reference/golden/` byte for byte, on every run;
/// `task fixtures` regenerates them.
#[test]
fn the_pages_are_the_golden_files() {
    let out = pages("golden");
    let again = pages("again");
    assert_eq!(files(&out), files(&again), "two runs differ");
    let golden = files(&fixtures().join("reference/golden"));
    let got = files(&out);
    assert_eq!(
        got.keys().collect::<Vec<_>>(),
        golden.keys().collect::<Vec<_>>()
    );
    for (name, bytes) in &golden {
        assert!(
            got[name] == *bytes,
            "{name} differs from fixtures/reference/golden; run task fixtures and review the diff"
        );
    }
}

#[test]
fn a_kind_whose_block_has_no_home_is_refused_by_name_and_nothing_is_written() {
    let dir = scratch("ghost");
    let format = dir.join("format.json");
    let mut table: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixtures().join("reference/format.json")).unwrap())
            .unwrap();
    table["kinds"]["ghost"] = "ghost".into();
    table["blocks"]["ghost"] = serde_json::json!({"from": "demo.nowhere.Thing", "fields": {}});
    table["kinds"]["spook"] = "spook".into();
    table["blocks"]["spook"] = serde_json::json!({"fields": {}});
    std::fs::write(&format, table.to_string()).unwrap();
    let out = dir.join("out");
    let a = args(&fixtures().join("reference/blocks"), &format, &out);
    let a: Vec<&str> = a.iter().map(String::as_str).collect();
    let run = cloudspec(&a);
    let err = String::from_utf8_lossy(&run.stderr);
    assert_eq!(run.status.code(), Some(1), "{err}");
    assert!(err.contains("kind ghost of block ghost"), "{err}");
    assert!(err.contains("demo.nowhere"), "{err}");
    assert!(err.contains("kind spook of block spook"), "{err}");
    assert!(!out.exists(), "a refused run writes no page");
}

#[test]
fn a_domain_outside_a_numbered_directory_is_refused_by_name() {
    let dir = scratch("unnumbered");
    let blocks = dir.join("blocks");
    let from = fixtures().join("reference/blocks");
    for (sub, file) in [
        ("0-base", "shared.yaml"),
        ("misc", "pools.yaml"),
        ("13-actors", "actors.yaml"),
    ] {
        let src = match file {
            "pools.yaml" => from.join("2-pools").join(file),
            _ => from.join(sub).join(file),
        };
        std::fs::create_dir_all(blocks.join(sub)).unwrap();
        std::fs::copy(src, blocks.join(sub).join(file)).unwrap();
    }
    let out = dir.join("out");
    let a = args(&blocks, &fixtures().join("reference/format.json"), &out);
    let a: Vec<&str> = a.iter().map(String::as_str).collect();
    let run = cloudspec(&a);
    let err = String::from_utf8_lossy(&run.stderr);
    assert_eq!(run.status.code(), Some(1), "{err}");
    assert!(
        err.contains("domain demo.pools has no file in a numbered directory"),
        "{err}"
    );
    assert!(!out.exists(), "a refused run writes no page");
}
