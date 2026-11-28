//! Every reference of every page resolves, as agenticspec-render's `Page::check` holds them: a
//! port names a node, a mark targets a node, a port declared on that node or a region, and a
//! node's region is a region or a node. The pages: each architecture under `fixtures/render/` and
//! each one under `architectures/` that the check accepts, each without and with its check result
//! and coverage.

use std::path::{Path, PathBuf};

use agenticspec_render::page::Page;
use serde_json::Value;

use super::super::{architectures, cloudspec, fixtures, scratch};
use super::render_file;

/// The architecture files directly in `dir`, sorted, without the files that lie beside one
/// (`*.binding.yaml`, `*.contract.yaml`, `*.load.yaml`).
fn architectures_in(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_file())
        .filter(|p| {
            let n = p.file_name().unwrap().to_string_lossy();
            n.ends_with(".yaml")
                && ![".binding.yaml", ".contract.yaml", ".load.yaml"]
                    .iter()
                    .any(|s| n.ends_with(s))
        })
        .collect();
    out.sort();
    out
}

fn stem(p: &Path) -> String {
    p.file_name()
        .unwrap()
        .to_string_lossy()
        .trim_end_matches(".yaml")
        .to_string()
}

/// `<stem><suffix>` beside `arch`, when it exists.
fn beside(arch: &Path, suffix: &str) -> Option<String> {
    let p = arch.with_file_name(format!("{}{suffix}", stem(arch)));
    p.is_file().then(|| p.to_string_lossy().into_owned())
}

/// One page: its name and the model `render html` writes for `arch` with `extra`.
fn page(name: &str, arch: &Path, extra: &[String]) -> (String, Value) {
    let extra: Vec<&str> = extra.iter().map(String::as_str).collect();
    let dir = name.replace([' ', '/'], "-");
    (
        name.to_string(),
        render_file(&dir, arch.to_str().unwrap(), &extra).1,
    )
}

/// The pages of every fixture under `fixtures/render/`: bare, with its binding when one lies
/// beside it, and with its check result and coverage too when either lies beside it.
fn fixture_pages() -> Vec<(String, Value)> {
    let mut out = Vec::new();
    for arch in architectures_in(&fixtures().join("render")) {
        let s = stem(&arch);
        let mut bare = Vec::new();
        if let Some(b) = beside(&arch, ".binding.yaml") {
            bare.extend(["--binding".to_string(), b]);
        }
        out.push(page(&format!("render/{s} bare"), &arch, &bare));
        let mut full = bare.clone();
        for (flag, suffix) in [("--check", ".check.json"), ("--coverage", ".coverage.json")] {
            if let Some(f) = beside(&arch, suffix) {
                full.extend([flag.to_string(), f]);
            }
        }
        if full.len() > bare.len() {
            out.push(page(&format!("render/{s} full"), &arch, &full));
        }
    }
    out
}

/// The pages of every architecture under `architectures/` that `cloudspec check` accepts: bare
/// (with its binding when one lies beside it), and with the check result `cloudspec check --json`
/// gives for it and the coverage `generate kubernetes` writes for it (when it writes one: a
/// refused generation writes it too). Returns the pages and the names of the refused files.
fn architecture_pages() -> (Vec<(String, Value)>, Vec<String>) {
    let mut out = Vec::new();
    let mut refused = Vec::new();
    for arch in architectures_in(&architectures()) {
        let s = stem(&arch);
        let path = arch.to_str().unwrap();
        let check = cloudspec(&["check", "--json", path]);
        if !check.status.success() {
            refused.push(s);
            continue;
        }
        let dir = scratch(&format!("inputs-{s}"));
        let check_file = dir.join("check.json");
        std::fs::write(&check_file, &check.stdout).unwrap();
        let mut bare = Vec::new();
        if let Some(b) = beside(&arch, ".binding.yaml") {
            bare.extend(["--binding".to_string(), b]);
        }
        let k8s = dir.join("kubernetes");
        let mut generate = vec![
            "generate",
            "kubernetes",
            "--from",
            path,
            "--out",
            k8s.to_str().unwrap(),
        ];
        generate.extend(bare.iter().map(String::as_str));
        cloudspec(&generate);
        let coverage = dir.join("kubernetes.coverage.json");
        out.push(page(&format!("architectures/{s} bare"), &arch, &bare));
        let mut full = bare.clone();
        full.extend(["--check".to_string(), check_file.to_string_lossy().into()]);
        if coverage.is_file() {
            full.extend(["--coverage".to_string(), coverage.to_string_lossy().into()]);
        }
        out.push(page(&format!("architectures/{s} full"), &arch, &full));
    }
    (out, refused)
}

/// The id of every region of a page, at any depth.
fn region_ids(model: &Value) -> Vec<String> {
    fn walk(rs: &Value, out: &mut Vec<String>) {
        for r in rs.as_array().into_iter().flatten() {
            out.push(r["id"].as_str().unwrap().to_string());
            walk(&r["regions"], out);
        }
    }
    let mut out = Vec::new();
    walk(&model["regions"], &mut out);
    out
}

/// Every reference of the page that names nothing, one line each.
fn unknown_references(model: &Value) -> Vec<String> {
    let nodes: Vec<&str> = model["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["id"].as_str().unwrap())
        .collect();
    let regions = region_ids(model);
    let is_region = |x: &str| regions.iter().any(|r| r == x);
    let ports: Vec<(&str, &str)> = model["ports"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["node"].as_str().unwrap(), p["name"].as_str().unwrap()))
        .collect();
    let mut out = Vec::new();
    for (node, name) in &ports {
        if !nodes.contains(node) {
            out.push(format!("port {node}.{name}: {node} is no node"));
        }
    }
    for m in model["marks"].as_array().unwrap() {
        let target = m["target"]["node"].as_str().unwrap();
        let rule = m["name"].as_str().unwrap();
        match m["target"]["port"].as_str() {
            Some(port) => {
                if !(nodes.contains(&target) && ports.contains(&(target, port))) {
                    out.push(format!(
                        "mark {rule} on {target}.{port}: no port {port} declared on a node {target}"
                    ));
                }
            }
            None => {
                if !nodes.contains(&target) && !is_region(target) {
                    out.push(format!(
                        "mark {rule} on {target}: {target} is no node and no region"
                    ));
                }
            }
        }
    }
    for n in model["nodes"].as_array().unwrap() {
        if let Some(region) = n["region"].as_str() {
            if !is_region(region) && !nodes.contains(&region) {
                out.push(format!(
                    "node {}: its region {region} is no region and no node",
                    n["id"].as_str().unwrap()
                ));
            }
        }
    }
    out
}

#[test]
fn every_reference_of_every_page_names_a_node_a_declared_port_or_a_region() {
    let (archs, refused) = architecture_pages();
    let accepted = archs.len() / 2;
    assert!(
        accepted >= 10,
        "{accepted} architectures accepted, refused: {refused:?}"
    );
    let pages: Vec<(String, Value)> = fixture_pages().into_iter().chain(archs).collect();
    let mut marks = 0;
    let mut failures = Vec::new();
    for (name, model) in &pages {
        marks += model["marks"].as_array().unwrap().len();
        failures.extend(
            unknown_references(model)
                .into_iter()
                .map(|f| format!("{name}: {f}")),
        );
        match serde_json::from_value::<Page>(model.clone()) {
            Ok(page) => {
                if let Err(e) = page.check() {
                    failures.push(format!("{name}: Page::check: {e}"));
                }
            }
            Err(e) => failures.push(format!("{name}: the renderer refuses the page: {e}")),
        }
    }
    assert!(marks > 0, "the pages carry marks");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The mark of each violation and warning of `fixtures/render/one-scope.check.json`: a scope
/// subject on its region, a link on its first end that is a node or a region, a subject that
/// names nothing on the page on the first node, a port the part does not declare on the part.
#[test]
fn a_mark_whose_subject_is_no_node_goes_on_its_region_or_the_written_node() {
    let arch = fixtures().join("render/one-scope.yaml");
    let check = fixtures().join("render/one-scope.check.json");
    let (_, model) = page(
        "one-scope",
        &arch,
        &["--check".to_string(), check.to_string_lossy().into()],
    );
    let targets: Vec<(String, String, Option<String>)> = model["marks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                m["name"].as_str().unwrap().to_string(),
                m["target"]["node"].as_str().unwrap().to_string(),
                m["target"]["port"].as_str().map(String::from),
            )
        })
        .collect();
    let want: Vec<(String, String, Option<String>)> = [
        ("single_point_of_failure", "api"),
        ("placement_form", "shop"),
        ("unknown_link_parts", "api"),
        ("parity_form", "web"),
        ("journey_broken", "web"),
        ("use_unresolved", "web"),
    ]
    .iter()
    .map(|(r, t)| (r.to_string(), t.to_string(), None))
    .collect();
    assert_eq!(targets, want);
    assert!(region_ids(&model).contains(&"shop".to_string()));
    let refusals = model["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["title"] == "Refusals")
        .expect("the panel Refusals");
    let parts: Vec<&str> = refusals["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r[0].as_str().unwrap())
        .collect();
    assert_eq!(
        parts,
        ["shop", "nowhere", "one-scope", "order", "web"],
        "the panel names each subject as written"
    );
    let ports: Vec<&str> = refusals["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r[1].as_str().unwrap())
        .collect();
    assert_eq!(
        ports,
        ["", "", "", "", "orders"],
        "the panel keeps the port"
    );
}
