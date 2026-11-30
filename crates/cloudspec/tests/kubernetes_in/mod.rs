//! `translate kubernetes`: a directory of rendered manifests (a Helm chart rendered before, never
//! by a test) to a `cloudspec-architecture/2` document and its coverage report
//! (`story:translate-in-helm`), and the round trip `generate kubernetes` then `translate
//! kubernetes` over every hand-written architecture the generator accepts.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Output;

use serde_json::Value as Json;
use serde_norway::Value;

use super::{architectures, cloudspec, coverage, files, fixtures, fx, ok, scratch};

mod claims;
mod fail_on;
mod kinds;
mod part_names;
mod readback;
mod round3;
mod secret_names;
mod strict_pools;

/// The rendered-manifest inputs with a golden translation: the input directory under
/// `fixtures/`, the golden directory under `fixtures/` and the stem of the architecture in it.
const SETS: [(&str, &str, &str); 4] = [
    ("kubernetes-in/shop", "cloudspec/kubernetes-shop", "shop"),
    ("kubernetes-in/media", "cloudspec/kubernetes-media", "media"),
    ("kubernetes-in/prod", "cloudspec/kubernetes-prod", "prod"),
    (
        "kubernetes-in/signal",
        "cloudspec/kubernetes-signal",
        "signal",
    ),
];

const SHOP: &str = "kubernetes-in/shop";

/// `translate kubernetes --from <dir> --out <scratch>/<stem>.yaml`: the run and the output path.
fn translate(from: &Path, name: &str, stem: &str) -> (Output, PathBuf) {
    let out = scratch(name).join(format!("{stem}.yaml"));
    let run = cloudspec(&[
        "translate",
        "kubernetes",
        "--from",
        from.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    (run, out)
}

fn translated(from: &Path, name: &str) -> (Value, Json) {
    let (run, out) = translate(from, name, "arch");
    assert!(
        run.status.success(),
        "translate kubernetes {}:\n{}{}",
        from.display(),
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let arch = serde_norway::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    (arch, coverage(&out.with_file_name("arch.coverage.json")))
}

fn y(text: &str) -> Value {
    serde_norway::from_str(text).unwrap()
}

/// A copy of a fixture directory, recursively, under the scratch directory of `name`.
fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let p = e.unwrap().path();
        let dest = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_dir(&p, &dest);
        } else {
            std::fs::copy(&p, &dest).unwrap();
        }
    }
}

fn entries(cov: &Json) -> Vec<&Json> {
    cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .collect()
}

#[test]
fn translate_kubernetes_matches_the_golden_architecture_and_coverage() {
    for (input, golden, stem) in SETS {
        let (run, out) = translate(&fixtures().join(input), &format!("golden-{stem}"), stem);
        assert!(
            run.status.success(),
            "{input}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            files(out.parent().unwrap()),
            files(&fixtures().join(golden)),
            "{input}"
        );
    }
}

#[test]
fn every_construct_of_the_first_round_is_read_from_the_rendered_manifests() {
    let (a, cov) = translated(&fixtures().join(SHOP), "constructs");
    let part = |n: &str| a["parts"][n].clone();
    assert_eq!(a["format"], y("cloudspec-architecture/2"));
    assert_eq!(part("shop")["kind"], y("scope"));

    let web = part("web");
    for (k, v) in [
        ("kind", "service"),
        ("in", "shop"),
        ("replicas", "2"),
        (
            "image",
            "registry.example/shop-web@sha256:a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1",
        ),
        ("claims", "{cpu_millis: 100, memory_mib: 64}"),
        ("limits", "{cpu_millis: 500, memory_mib: 128}"),
        (
            "ports",
            "[{port: 8080, bind: all, name: http, protocol: http, published: 80}]",
        ),
        (
            "checks",
            "{ready: {kind: http, path: /ready, port: 8080}, alive: {kind: tcp, port: 8080}}",
        ),
        (
            "environment",
            "{LOG_LEVEL: info, API_URL: 'http://api.shop.svc:9000', SESSION_KEY: {secret: web-session}, THEME: dark}",
        ),
        ("args", "[--port, '8080']"),
        ("spread", "{over: node, required: true}"),
    ] {
        assert_eq!(web[k], y(v), "web.{k}");
    }
    assert!(web.get("shape").is_none(), "a Deployment is shape service");

    let api = part("api");
    for (k, v) in [
        ("replicas", "3"),
        ("ports", "[9000]"),
        ("claims", "{cpu_millis: 250, memory_mib: 256}"),
        ("checks", "{ready: {kind: exec, command: [cat, /tmp/ready]}}"),
        ("environment", "{DATABASE_URL: {secret: database, key: url}}"),
        ("secrets", "[api-env]"),
        (
            "secret_files",
            "[{secret: api-tls, path: /etc/api/tls}, {secret: api-signing, key: private.pem, path: /etc/api/signing/private.pem}]",
        ),
        ("spread", "{over: node, required: false}"),
        ("needs", "[{contract: cluster_api}]"),
        ("egress", "['203.0.113.0/24:443']"),
    ] {
        assert_eq!(api[k], y(v), "api.{k}");
    }
    assert!(api.get("limits").is_none(), "no ceiling above the requests");

    let db = part("db");
    for (k, v) in [
        ("replicas", "3"),
        ("claims", "{cpu_millis: 250, memory_mib: 512}"),
        ("limits", "{memory_mib: 1024}"),
        ("checks", "{startup: {kind: tcp, port: 5432}}"),
        ("spread", "{over: zone, required: true}"),
        ("ports", "[{port: 5432, bind: all, name: sql}]"),
    ] {
        assert_eq!(db[k], y(v), "db.{k}");
    }
    let data = part("data");
    for (k, v) in [
        ("kind", "volume"),
        ("per", "db"),
        ("access", "read_write_once"),
        ("size", "10Gi"),
        ("sharing", "exclusive"),
        ("mount", "/var/lib/db"),
    ] {
        assert_eq!(data[k], y(v), "data.{k}");
    }
    let uploads = part("uploads");
    for (k, v) in [
        ("kind", "volume"),
        ("in", "api"),
        ("access", "read_write_many"),
        ("size", "5Gi"),
        ("sharing", "shared_read_write"),
        ("mount", "/var/uploads"),
    ] {
        assert_eq!(uploads[k], y(v), "uploads.{k}");
    }

    let agent = part("log-agent");
    assert_eq!(agent["shape"], y("daemon"));
    assert!(
        agent.get("replicas").is_none(),
        "a DaemonSet has no replicas"
    );
    assert_eq!(agent["limits"], y("{cpu_millis: 200, memory_mib: 64}"));
    let migrate = part("migrate");
    assert_eq!(migrate["shape"], y("job"));
    assert_eq!(migrate["replicas"], y("1"));
    assert_eq!(migrate["args"], y("[migrate, --to, latest]"));
    let report = part("report");
    assert_eq!(report["shape"], y("schedule"));
    assert_eq!(report["calendar"], y("'0 3 * * *'"));

    let links: BTreeSet<(String, String)> = a["links"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["from"].as_str().unwrap().to_owned(),
                l["to"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    let want: BTreeSet<(String, String)> = [
        ("api", "db"),
        ("migrate", "db"),
        ("report", "api"),
        ("web", "api"),
    ]
    .iter()
    .map(|(f, t)| ((*f).to_owned(), (*t).to_owned()))
    .collect();
    assert_eq!(links, want);
    assert_eq!(a["border"], y("[web]"));

    let steps = cov["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0]["step"], "translate kubernetes");
    assert_eq!(steps[0]["source"]["format"], "kubernetes-manifests");
    assert_eq!(steps[0]["counts"]["refused"], 0);
    let objects: BTreeSet<&str> = entries(&cov)
        .iter()
        .map(|e| e["object"].as_str().unwrap())
        .collect();
    for o in [
        "Namespace shop",
        "Deployment shop/web",
        "StatefulSet shop/db",
        "DaemonSet shop/log-agent",
        "Job shop/migrate",
        "CronJob shop/report",
        "Service shop/web",
        "Service shop/db-headless",
        "Ingress shop/web",
        "ConfigMap shop/web-config",
        "ConfigMap shop/api-files",
        "Secret shop/web-session",
        "Secret shop/api-env",
        "PersistentVolumeClaim shop/uploads",
        "ServiceAccount shop/api",
        "NetworkPolicy shop/default-deny",
        "NetworkPolicy shop/api",
    ] {
        assert!(objects.contains(o), "coverage lists {o}");
    }
}

#[test]
fn no_secret_value_reaches_the_architecture_or_the_coverage() {
    let (run, out) = translate(&fixtures().join(SHOP), "secret-values", "arch");
    assert!(run.status.success());
    let arch = std::fs::read_to_string(&out).unwrap();
    let cov = std::fs::read_to_string(out.with_file_name("arch.coverage.json")).unwrap();
    for value in [
        "YWFhYWFhYWFhYWFh",
        "aaaaaaaaaaaa",
        "synthetic-feature-token-91c2",
    ] {
        assert!(!arch.contains(value), "the architecture holds {value}");
        assert!(!cov.contains(value), "the coverage holds {value}");
    }
}

#[test]
fn a_custom_resource_not_in_the_kinds_table_is_refused_by_name_as_foreign() {
    let dir = scratch("foreign").join("in");
    copy_dir(&fixtures().join(SHOP), &dir);
    std::fs::write(
        dir.join("widget.yaml"),
        "apiVersion: example.org/v1\nkind: Widget\nmetadata:\n  name: blue\n  namespace: shop\nspec:\n  size: 3\n",
    )
    .unwrap();
    let (run, out) = translate(&dir, "foreign-out", "arch");
    assert_eq!(run.status.code(), Some(1), "a refusal exits 1");
    assert!(
        out.exists(),
        "the architecture is written without the refused object"
    );
    let cov = coverage(&out.with_file_name("arch.coverage.json"));
    let refused: Vec<(&str, &str)> = entries(&cov)
        .into_iter()
        .filter(|e| e["status"] == "refused")
        .map(|e| (e["object"].as_str().unwrap(), e["rule"].as_str().unwrap()))
        .collect();
    assert_eq!(refused, vec![("Widget shop/blue", "foreign")]);
    assert!(String::from_utf8_lossy(&run.stderr).contains("Widget shop/blue"));
}

#[test]
fn the_same_rendered_manifests_give_the_same_bytes_twice() {
    let (a, x) = translate(&fixtures().join(SHOP), "twice-a", "arch");
    let (b, y) = translate(&fixtures().join(SHOP), "twice-b", "arch");
    assert!(a.status.success() && b.status.success());
    assert_eq!(std::fs::read(&x).unwrap(), std::fs::read(&y).unwrap());
    assert_eq!(
        std::fs::read(x.with_file_name("arch.coverage.json")).unwrap(),
        std::fs::read(y.with_file_name("arch.coverage.json")).unwrap()
    );
}

#[test]
fn an_image_without_a_digest_becomes_a_registry_need_with_loss() {
    let dir = scratch("tagged").join("in");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("deployment.yaml"),
        "apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: web\n  namespace: shop\nspec:\n  selector:\n    matchLabels: {app: web}\n  template:\n    metadata:\n      labels: {app: web}\n    spec:\n      containers:\n      - name: web\n        image: registry.example/web:1.4\n",
    )
    .unwrap();
    let (a, cov) = translated(&dir, "tagged-out");
    let web = &a["parts"]["web"];
    assert!(web.get("image").is_none());
    assert_eq!(
        web["needs"],
        y("[{contract: container_registry, image: registry.example/web, tag: '1.4'}]")
    );
    let e = entries(&cov)
        .into_iter()
        .find(|e| e["object"] == "Deployment shop/web: containers[0].image")
        .unwrap();
    assert_eq!(e["status"], "mapped_with_loss", "{e}");
}

#[test]
fn a_service_of_shape_job_schedule_or_daemon_is_generated_as_a_job_a_cronjob_or_a_daemonset() {
    let dir = scratch("service-shapes");
    let arch = dir.join("shapes.yaml");
    std::fs::write(
        &arch,
        "format: cloudspec-architecture/2\narchitecture: shapes\nparts:\n  shop:\n    kind: scope\n  migrate:\n    kind: service\n    shape: job\n    in: shop\n    replicas: 1\n    image: registry.example/m@sha256:1111111111111111111111111111111111111111111111111111111111111111\n  report:\n    kind: service\n    shape: schedule\n    calendar: '0 3 * * *'\n    in: shop\n    image: registry.example/r@sha256:2222222222222222222222222222222222222222222222222222222222222222\n  log-agent:\n    kind: service\n    shape: daemon\n    in: shop\n    image: registry.example/l@sha256:3333333333333333333333333333333333333333333333333333333333333333\n",
    )
    .unwrap();
    let out = dir.join("out");
    ok(&[
        "generate",
        "kubernetes",
        "--from",
        arch.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    let names: BTreeSet<String> = files(&out).into_keys().collect();
    for f in [
        "job-shop-migrate.yaml",
        "cronjob-shop-report.yaml",
        "daemonset-shop-log-agent.yaml",
    ] {
        assert!(names.contains(f), "{f} in {names:?}");
    }
    let cron: Value =
        serde_norway::from_slice(&std::fs::read(out.join("cronjob-shop-report.yaml")).unwrap())
            .unwrap();
    assert_eq!(cron["spec"]["schedule"], y("'0 3 * * *'"));
    let daemon: Value = serde_norway::from_slice(
        &std::fs::read(out.join("daemonset-shop-log-agent.yaml")).unwrap(),
    )
    .unwrap();
    assert!(daemon["spec"].get("replicas").is_none());
    assert_eq!(daemon["apiVersion"], y("apps/v1"));
}

#[test]
fn the_usage_names_translate_kubernetes() {
    let run = cloudspec(&[]);
    assert!(String::from_utf8_lossy(&run.stderr).contains(
        "cloudspec translate kubernetes --from <directory> --out <architecture.yaml> [--coverage <file>]"
    ));
}

// The round trip: `generate kubernetes` of a hand-written architecture, then `translate
// kubernetes` of its output.

/// The hand-written architectures `generate kubernetes` refuses, so outside the round trip.
const REFUSED_BY_GENERATE: [&str; 9] = [
    "ess-system",
    "groups-host",
    "host-daemon",
    "host-pool",
    "host-secrets",
    "model-gateway",
    "model-gateway-host",
    "workload-config-host",
    "workload-scratch-host",
];

/// A field of every link that does not come back, with the reason: the manifests do not carry
/// it.
const LINK_FIELDS_LOST: [(&str, &str); 8] = [
    (
        "carries",
        "a NetworkPolicy lets pods reach pods on ports; what a link carries is not in it",
    ),
    (
        "protocol",
        "a NetworkPolicy names TCP, UDP or SCTP ports, not a link's application protocol",
    ),
    (
        "data",
        "a data link is written as the reach between its ends; the data set it moves is not in a manifest",
    ),
    (
        "criticality",
        "what a caller loses when its target fails is not in a manifest",
    ),
    (
        "on_failure",
        "what a caller does when its target fails is not in a manifest",
    ),
    (
        "fallback",
        "the part a caller calls instead is not in a manifest",
    ),
    (
        "retry",
        "how often and after what wait a caller calls again is not in a manifest",
    ),
    (
        "to_port",
        "the rule names the target's served ports, not the port the link names",
    ),
];

const ACTOR: &str = "an actor outside the cluster: generate kubernetes writes no object for it";
const EXTERNAL: &str = "an external dependency: never deployed, no object written";
const GROUP: &str = "a group has no runtime meaning: generate kubernetes strips it";
const FROM_OUTSIDE: &str = "a link from an actor: the target's served port is open to any source, no rule names the caller";
const TO_EXTERNAL: &str =
    "a link to an external dependency: no rule is written for a part that is no unit";
const MERGED: &str = "a second link between the same two workloads: a NetworkPolicy allows the pair once, so the links merge into one";
const AGENT_KIND: &str = "Kubernetes has no agent kind: the agent runs as a Job of its runtime image and comes back as a service of shape job";
const AGENT_KIND_SERVICE: &str = "Kubernetes has no agent kind: the agent runs as a Deployment of its runtime image and comes back as a service";
const AGENT_KIND_SCHEDULE: &str = "Kubernetes has no agent kind: the agent runs as a CronJob of its runtime image and comes back as a service of shape schedule";
const AGENT_ENV: &str =
    "a variable generate kubernetes writes for the agent's runtime: it comes back as declared";
const NODE_POOL: &str = "a node pool of the target: plain manifests hold no object for it, only the label cloudspec/pool its nodes carry";
const SCOPE_POOL: &str = "the pool of its scope's placement: generate kubernetes writes it as the node affinity of each pod, which reads back as the workload's own node.pool";
const SCOPE_POOLS: &str = "the pool its scope's pools choose for it, the default or the first of the arch it names: generate kubernetes writes it as the node affinity of each pod, which reads back as the workload's own node.pool";
const RANGE_NAME: &str = "a range of UDP ports has no Service port, so its name is in no object";
const MIXED_LB: &str =
    "a load balancer of TCP and UDP ports: the endpoint's protocol is neither, so none is written";
const FRONTEND_KIND: &str = "Kubernetes has no frontend kind: the web bundle runs as a Deployment of its static image and comes back as a service";
const FRONTEND_ROUTE: &str = "the route of a frontend is written as the container port of its static server, which reads back as a served port";
const INGRESS_HOST: &str = "a public endpoint before a frontend is written as the host of the frontend's Ingress rule; translate kubernetes reads an Ingress's hosts and paths as a loss";

/// The parts a translation adds to one hand-written architecture, with the reason, and the links
/// to or from them: what the manifests say that the architecture said otherwise.
const GAINED: [(&str, &str, &str); 1] = [(
    "l4-media",
    "media-node",
    "media is on the border with no endpoint before it; its pods on the host network serve a UDP range that no Service fronts, which reads back as an endpoint of kind node_address",
)];

/// What one hand-written architecture does not give back, by its object path (a part, a link by
/// index, a field of a part; for a variable the generator adds, its path in the translation).
const LOST: [(&str, &str, &str); 78] = [
    ("minimal", "parts.customer", ACTOR),
    ("minimal", "links[0]", FROM_OUTSIDE),
    ("refs", "parts.customer", ACTOR),
    ("refs", "links[0]", FROM_OUTSIDE),
    ("groups", "parts.storefront", GROUP),
    ("groups", "parts.catalog", GROUP),
    ("groups", "parts.checkout", GROUP),
    ("groups", "parts.accounts", GROUP),
    ("groups", "parts.operations", GROUP),
    ("groups", "parts.reporting", GROUP),
    ("groups", "parts.customer", ACTOR),
    ("groups", "parts.operator", ACTOR),
    ("groups", "parts.payment-provider", EXTERNAL),
    ("groups", "parts.mail-relay", EXTERNAL),
    ("groups", "links[0]", FROM_OUTSIDE),
    ("groups", "links[18]", TO_EXTERNAL),
    ("groups", "links[21]", TO_EXTERNAL),
    ("groups", "links[22]", TO_EXTERNAL),
    ("groups", "links[30]", FROM_OUTSIDE),
    ("host-services", "links[1]", MERGED),
    ("host-services", "links[2]", MERGED),
    ("host-services", "parts.runner.node", SCOPE_POOL),
    ("journeys", "parts.customer", ACTOR),
    ("journeys", "links[0]", FROM_OUTSIDE),
    ("tiers", "parts.storefront", GROUP),
    ("tiers", "parts.ordering", GROUP),
    ("tiers", "parts.customer", ACTOR),
    ("tiers", "links[0]", FROM_OUTSIDE),
    ("l4-media", "parts.caller", ACTOR),
    ("l4-media", "links[0]", FROM_OUTSIDE),
    ("l4-media", "links[3]", FROM_OUTSIDE),
    ("l4-media", "parts.signalling-edge.protocol", MIXED_LB),
    ("l4-media", "parts.media.ports[1].name", RANGE_NAME),
    ("node-address", "parts.caller", ACTOR),
    ("node-address", "links[0]", FROM_OUTSIDE),
    ("node-pools", "parts.general", NODE_POOL),
    ("node-pools", "parts.arm", NODE_POOL),
    ("node-pools", "parts.fixed", NODE_POOL),
    ("node-pools", "parts.customer", ACTOR),
    ("node-pools", "links[0]", FROM_OUTSIDE),
    ("node-pools", "parts.ledger.node", SCOPE_POOL),
    ("scope-pools", "parts.general", NODE_POOL),
    ("scope-pools", "parts.arm", NODE_POOL),
    ("scope-pools", "parts.customer", ACTOR),
    ("scope-pools", "links[0]", FROM_OUTSIDE),
    ("scope-pools", "parts.gateway.node", SCOPE_POOLS),
    ("scope-pools", "parts.search.node", SCOPE_POOLS),
    ("workload-config", "parts.assistant.kind", AGENT_KIND),
    (
        "workload-config",
        "parts.assistant.environment.CLOUDSPEC_AGENT_DOCUMENT",
        AGENT_ENV,
    ),
    (
        "workload-config",
        "parts.assistant.environment.CLOUDSPEC_AGENT_DIGEST",
        AGENT_ENV,
    ),
    ("agents", "parts.backfill.kind", AGENT_KIND),
    (
        "agents",
        "parts.backfill.environment.CLOUDSPEC_AGENT_DOCUMENT",
        AGENT_ENV,
    ),
    (
        "agents",
        "parts.backfill.environment.CLOUDSPEC_AGENT_DIGEST",
        AGENT_ENV,
    ),
    ("agents", "parts.intake.kind", AGENT_KIND_SERVICE),
    (
        "agents",
        "parts.intake.environment.CLOUDSPEC_AGENT_DOCUMENT",
        AGENT_ENV,
    ),
    (
        "agents",
        "parts.intake.environment.CLOUDSPEC_AGENT_DIGEST",
        AGENT_ENV,
    ),
    ("agents", "parts.summary.kind", AGENT_KIND_SCHEDULE),
    (
        "agents",
        "parts.summary.environment.CLOUDSPEC_AGENT_DOCUMENT",
        AGENT_ENV,
    ),
    (
        "agents",
        "parts.summary.environment.CLOUDSPEC_AGENT_DIGEST",
        AGENT_ENV,
    ),
    ("workload-scratch", "parts.assistant.kind", AGENT_KIND),
    (
        "workload-scratch",
        "parts.assistant.environment.CLOUDSPEC_AGENT_DOCUMENT",
        AGENT_ENV,
    ),
    (
        "workload-scratch",
        "parts.assistant.environment.CLOUDSPEC_AGENT_DIGEST",
        AGENT_ENV,
    ),
    ("workload-scratch", "parts.web.kind", FRONTEND_KIND),
    ("workload-scratch", "parts.web.ports", FRONTEND_ROUTE),
    ("egress-hosts", "parts.operator", ACTOR),
    ("egress-hosts", "links[0]", FROM_OUTSIDE),
    ("endpoint-host", "parts.customer", ACTOR),
    ("endpoint-host", "parts.operator", ACTOR),
    ("endpoint-host", "parts.www", INGRESS_HOST),
    ("endpoint-host", "parts.backoffice", INGRESS_HOST),
    ("endpoint-host", "links[0]", INGRESS_HOST),
    ("endpoint-host", "links[1]", INGRESS_HOST),
    ("endpoint-host", "links[2]", INGRESS_HOST),
    ("endpoint-host", "links[3]", INGRESS_HOST),
    ("endpoint-host", "parts.web.kind", FRONTEND_KIND),
    ("endpoint-host", "parts.web.ports", FRONTEND_ROUTE),
    ("endpoint-host", "parts.admin.kind", FRONTEND_KIND),
    ("endpoint-host", "parts.admin.ports", FRONTEND_ROUTE),
];

/// A text of an environment value as the generator reads it: a string, a number or a bool as
/// written; a secret by name with its key (the variable name when none is given).
fn env_value(name: &str, v: &Value) -> String {
    match v {
        Value::Mapping(_) => format!(
            "secret {} key {}",
            v["secret"].as_str().unwrap(),
            v.get("key").and_then(Value::as_str).unwrap_or(name)
        ),
        Value::String(s) => format!("text {s}"),
        Value::Number(n) => format!("text {n}"),
        Value::Bool(b) => format!("text {b}"),
        other => panic!("{name}: {other:?}"),
    }
}

fn environment(p: &Value, drop: &BTreeSet<String>) -> BTreeMap<String, String> {
    p.get("environment")
        .and_then(Value::as_mapping)
        .map(|m| {
            m.iter()
                .map(|(k, v)| (k.as_str().unwrap().to_owned(), v))
                .filter(|(k, _)| !drop.contains(k))
                .map(|(k, v)| {
                    let t = env_value(&k, v);
                    (k, t)
                })
                .collect()
        })
        .unwrap_or_default()
}

fn spread(p: &Value) -> Option<(String, bool)> {
    p.get("spread").map(|s| {
        (
            s["over"].as_str().unwrap().to_owned(),
            s.get("required").and_then(Value::as_bool).unwrap_or(false),
        )
    })
}

fn secret_files(p: &Value) -> Vec<(String, Option<String>, String)> {
    p.get("secret_files")
        .and_then(Value::as_sequence)
        .map(|fs| {
            fs.iter()
                .map(|f| {
                    (
                        f["secret"].as_str().unwrap().to_owned(),
                        f.get("key").and_then(Value::as_str).map(String::from),
                        f["path"].as_str().unwrap().to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn args(p: &Value) -> Vec<String> {
    p.get("args")
        .and_then(Value::as_sequence)
        .map(|a| {
            a.iter()
                .map(|x| match x {
                    Value::String(s) => s.clone(),
                    other => serde_norway::to_string(other).unwrap().trim().to_owned(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The scratch directories of a part: path, size, medium (`disk` when none is given, the default).
fn scratch_dirs(p: &Value) -> Vec<(String, Option<String>, String)> {
    p.get("scratch")
        .and_then(Value::as_sequence)
        .map(|xs| {
            xs.iter()
                .map(|x| {
                    (
                        x["path"].as_str().unwrap().to_owned(),
                        x.get("size").and_then(Value::as_str).map(String::from),
                        x.get("medium")
                            .and_then(Value::as_str)
                            .unwrap_or("disk")
                            .to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The served ports of a part: the address form (`tcp` for a number, `port` or `tcp`; `udp`,
/// `tcp_udp`, `udp_range`), its number or range, and its name. A TCP port's name, `bind`,
/// `protocol` and `published` are not compared: the round trip of the first round holds the
/// numbers.
fn served(p: &Value) -> Vec<(String, String, Option<String>)> {
    p.get("ports")
        .and_then(Value::as_sequence)
        .map(|xs| {
            xs.iter()
                .map(|x| {
                    if let Some(n) = x.as_u64() {
                        return ("tcp".to_owned(), n.to_string(), None);
                    }
                    let name = x.get("name").and_then(Value::as_str).map(String::from);
                    for k in ["udp", "tcp_udp"] {
                        if let Some(n) = x.get(k).and_then(Value::as_u64) {
                            return (k.to_owned(), n.to_string(), name);
                        }
                    }
                    if let Some(r) = x.get("udp_range").and_then(Value::as_sequence) {
                        let r: Vec<String> =
                            r.iter().map(|n| n.as_u64().unwrap().to_string()).collect();
                        return ("udp_range".to_owned(), r.join("-"), name);
                    }
                    let n = x
                        .get("port")
                        .or_else(|| x.get("tcp"))
                        .and_then(Value::as_u64);
                    ("tcp".to_owned(), n.unwrap().to_string(), None)
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The parts of an architecture as `(block, kind)` by name.
fn parts(a: &Value) -> BTreeMap<String, (String, Option<String>)> {
    a["parts"]
        .as_mapping()
        .unwrap()
        .iter()
        .map(|(k, p)| {
            (
                k.as_str().unwrap().to_owned(),
                (
                    super::block_of(p),
                    p.get("kind").and_then(Value::as_str).map(String::from),
                ),
            )
        })
        .collect()
}

/// The architecture as `generate kubernetes` reads it with the binding at `binding`: each
/// variable of `programs.<part>.environment` added to the part's own `environment`.
fn with_bound_environment(arch: &mut Value, binding: &Path) {
    let b: Value = serde_norway::from_slice(&std::fs::read(binding).unwrap()).unwrap();
    let Some(programs) = b.get("programs").and_then(Value::as_mapping) else {
        return;
    };
    for (pn, prog) in programs {
        let Some(env) = prog.get("environment").and_then(Value::as_mapping) else {
            continue;
        };
        let part = &mut arch["parts"][pn.as_str().unwrap()];
        if !part.get("environment").is_some_and(Value::is_mapping) {
            part["environment"] = Value::Mapping(serde_norway::Mapping::new());
        }
        let own = part["environment"].as_mapping_mut().unwrap();
        for (k, v) in env {
            own.insert(k.clone(), v.clone());
        }
    }
}

#[test]
fn generate_then_translate_gives_back_the_parts_links_spread_limits_and_workload_config() {
    let mut names = Vec::new();
    for e in std::fs::read_dir(architectures()).unwrap() {
        let p = e.unwrap().path();
        let n = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_file()
            && n.ends_with(".yaml")
            && !n.ends_with(".binding.yaml")
            && !n.ends_with(".contract.yaml")
            && !n.ends_with(".load.yaml")
        {
            names.push(n.trim_end_matches(".yaml").to_owned());
        }
    }
    names.sort();
    let mut used: BTreeSet<(String, String)> = BTreeSet::new();
    let mut gained_used: BTreeSet<(String, String)> = BTreeSet::new();
    let mut fields_used: BTreeSet<&str> = BTreeSet::new();
    let mut refused = Vec::new();
    let mut accepted = Vec::new();
    for name in &names {
        let from = fx(&format!("architectures/{name}.yaml"));
        let binding = architectures().join(format!("{name}.binding.yaml"));
        let out = scratch(&format!("round-{name}")).join("manifests");
        let mut args_ = vec![
            "generate".to_owned(),
            "kubernetes".into(),
            "--from".into(),
            from.clone(),
            "--out".into(),
            out.to_string_lossy().into_owned(),
        ];
        if binding.is_file() {
            args_.push("--binding".into());
            args_.push(binding.to_string_lossy().into_owned());
        }
        let refs: Vec<&str> = args_.iter().map(String::as_str).collect();
        if !cloudspec(&refs).status.success() {
            refused.push(name.as_str());
            continue;
        }
        accepted.push(name.as_str());
        let (back, _) = translated(&out, &format!("round-{name}-back"));
        let mut orig: Value = serde_norway::from_slice(&std::fs::read(&from).unwrap()).unwrap();
        if binding.is_file() {
            with_bound_environment(&mut orig, &binding);
        }
        let lost = |path: &str| LOST.iter().any(|(a, p, _)| a == name && *p == path);
        let mut mark = |path: &str| {
            used.insert((name.clone(), path.to_owned()));
        };

        // Parts: the same names, blocks and kinds.
        let mut want = parts(&orig);
        for pn in want.keys() {
            if lost(&format!("parts.{pn}")) {
                mark(&format!("parts.{pn}"));
            }
        }
        want.retain(|pn, _| !lost(&format!("parts.{pn}")));
        let gained = |p: &str| GAINED.iter().any(|(a, g, _)| a == name && *g == p);
        let mut got = parts(&back);
        got.retain(|pn, _| {
            if gained(pn) {
                gained_used.insert((name.clone(), pn.clone()));
                false
            } else {
                true
            }
        });
        assert_eq!(
            want.keys().collect::<Vec<_>>(),
            got.keys().collect::<Vec<_>>(),
            "{name}: part names"
        );
        for (pn, (block, kind)) in &want {
            assert_eq!(&got[pn].0, block, "{name}: parts.{pn}.block");
            if lost(&format!("parts.{pn}.kind")) {
                mark(&format!("parts.{pn}.kind"));
                assert_ne!(
                    &got[pn].1, kind,
                    "{name}: parts.{pn}.kind is listed as lost"
                );
            } else {
                assert_eq!(&got[pn].1, kind, "{name}: parts.{pn}.kind");
            }
        }

        // The workload fields: spread, limits, environment, args and secret files.
        for (pn, (block, _)) in &want {
            if block != "workloads" {
                continue;
            }
            let (o, b) = (&orig["parts"][pn.as_str()], &back["parts"][pn.as_str()]);
            assert_eq!(spread(o), spread(b), "{name}: parts.{pn}.spread");
            assert_eq!(
                o.get("limits"),
                b.get("limits"),
                "{name}: parts.{pn}.limits"
            );
            let extra: BTreeSet<String> = b
                .get("environment")
                .and_then(Value::as_mapping)
                .into_iter()
                .flat_map(|m| m.keys())
                .map(|k| k.as_str().unwrap().to_owned())
                .filter(|k| lost(&format!("parts.{pn}.environment.{k}")))
                .collect();
            for k in &extra {
                mark(&format!("parts.{pn}.environment.{k}"));
            }
            assert_eq!(
                environment(o, &BTreeSet::new()),
                environment(b, &extra),
                "{name}: parts.{pn}.environment"
            );
            assert_eq!(args(o), args(b), "{name}: parts.{pn}.args");
            assert_eq!(
                secret_files(o),
                secret_files(b),
                "{name}: parts.{pn}.secret_files"
            );

            // Node requirements, tolerations, scratch directories, ports and the network.
            for key in ["node", "tolerations"] {
                let path = format!("parts.{pn}.{key}");
                if lost(&path) {
                    mark(&path);
                    assert_ne!(o.get(key), b.get(key), "{name}: {path} is listed as lost");
                } else {
                    assert_eq!(o.get(key), b.get(key), "{name}: {path}");
                }
            }
            assert_eq!(
                scratch_dirs(o),
                scratch_dirs(b),
                "{name}: parts.{pn}.scratch"
            );
            let mut want_ports = served(o);
            for (i, p) in want_ports.iter_mut().enumerate() {
                let path = format!("parts.{pn}.ports[{i}].name");
                if lost(&path) {
                    mark(&path);
                    assert!(p.2.take().is_some(), "{name}: {path} is listed as lost");
                }
            }
            let path = format!("parts.{pn}.ports");
            if lost(&path) {
                mark(&path);
                assert_ne!(want_ports, served(b), "{name}: {path} is listed as lost");
            } else {
                assert_eq!(want_ports, served(b), "{name}: {path}");
            }
            assert_eq!(
                o.get("network")
                    .and_then(Value::as_str)
                    .unwrap_or("isolated"),
                b.get("network")
                    .and_then(Value::as_str)
                    .unwrap_or("isolated"),
                "{name}: parts.{pn}.network"
            );
        }

        // Endpoints: the kind, the protocol, the layer and whether the load balancer is its own.
        for (pn, (block, _)) in &want {
            if block != "endpoints" {
                continue;
            }
            let (o, b) = (&orig["parts"][pn.as_str()], &back["parts"][pn.as_str()]);
            for key in ["protocol", "layer", "dedicated"] {
                let path = format!("parts.{pn}.{key}");
                if lost(&path) {
                    mark(&path);
                    assert_ne!(o.get(key), b.get(key), "{name}: {path} is listed as lost");
                } else {
                    assert_eq!(o.get(key), b.get(key), "{name}: {path}");
                }
            }
        }

        // Links: the same ends; every other field of a link is one the manifests do not carry.
        let mut want_links: Vec<(String, String)> = Vec::new();
        for (i, l) in orig["links"]
            .as_sequence()
            .map(Vec::as_slice)
            .unwrap_or(&[])
            .iter()
            .enumerate()
        {
            for (k, _) in l.as_mapping().unwrap() {
                let k = k.as_str().unwrap();
                if !matches!(k, "from" | "to") {
                    let known = LINK_FIELDS_LOST.iter().find(|(f, _)| *f == k);
                    assert!(known.is_some(), "{name}: links[{i}].{k} is no listed loss");
                    fields_used.insert(known.unwrap().0);
                }
            }
            if lost(&format!("links[{i}]")) {
                mark(&format!("links[{i}]"));
                continue;
            }
            want_links.push((
                l["from"].as_str().unwrap().to_owned(),
                l["to"].as_str().unwrap().to_owned(),
            ));
        }
        let mut got_links: Vec<(String, String)> = back["links"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|l| {
                let keys: BTreeSet<&str> = l
                    .as_mapping()
                    .unwrap()
                    .keys()
                    .map(|k| k.as_str().unwrap())
                    .collect();
                assert_eq!(
                    keys,
                    BTreeSet::from(["from", "to", "source"]),
                    "{name}: {l:?}"
                );
                (
                    l["from"].as_str().unwrap().to_owned(),
                    l["to"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        want_links.sort();
        got_links.retain(|(f, t)| !gained(f) && !gained(t));
        got_links.sort();
        assert_eq!(want_links, got_links, "{name}: links");
    }
    assert_eq!(
        refused, REFUSED_BY_GENERATE,
        "the architectures generate refuses"
    );
    assert_eq!(accepted.len(), 18, "{accepted:?}");
    let listed: BTreeSet<(String, String)> = LOST
        .iter()
        .map(|(a, p, _)| ((*a).to_owned(), (*p).to_owned()))
        .collect();
    let gained_listed: BTreeSet<(String, String)> = GAINED
        .iter()
        .map(|(a, p, _)| ((*a).to_owned(), (*p).to_owned()))
        .collect();
    assert_eq!(
        gained_listed, gained_used,
        "listed gains that no longer happen"
    );
    let stale: Vec<&(String, String)> = listed.difference(&used).collect();
    assert!(
        stale.is_empty(),
        "listed losses that no longer happen: {stale:?}"
    );
    let all_fields: BTreeSet<&str> = LINK_FIELDS_LOST.iter().map(|(f, _)| *f).collect();
    assert_eq!(
        fields_used, all_fields,
        "every listed link field is lost somewhere"
    );
}
