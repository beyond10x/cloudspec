//! What weft runs today: one row per construct of an architecture, mapped (`Runs::Yes`, with the
//! weft construct it becomes) or refused by name (`Runs::No`). The generator decides by this table
//! alone, so it shrinks as weft grows. A refused entry's note is [`NOT_YET`], the row's `what`
//! and the name of the object.

pub const NOT_YET: &str = "weft does not run this yet";

pub enum Runs {
    Yes(&'static str),
    No(&'static str),
}

pub struct Row {
    pub what: &'static str,
    pub runs: Runs,
}

pub const SNIPPET: usize = 0;
pub const COMMAND: usize = 1;
pub const ENVIRONMENT: usize = 2;
pub const SCOPE: usize = 3;
pub const EXTERNAL: usize = 4;
pub const BORDER_EXTERNAL: usize = 5;
pub const SERVICE: usize = 6;
pub const AGENT: usize = 7;
pub const FRONTEND: usize = 8;
pub const OTHER_KIND: usize = 9;
pub const PORT: usize = 10;
pub const EGRESS: usize = 11;
pub const LINK: usize = 12;
pub const BORDER_INGRESS: usize = 13;
pub const SECRET: usize = 14;
pub const VOLUME: usize = 15;
pub const OTHER_RESOURCE: usize = 16;
pub const SNIPPET_FIELD: usize = 17;
pub const COMMAND_MISSING: usize = 18;
pub const ENVIRONMENT_INVALID: usize = 19;
pub const OTHER_BLOCK: usize = 20;

pub const TABLE: [Row; 21] = [
    Row {
        what: "one bounded command on the local placement, package kind snippet",
        runs: Runs::Yes("cloud.workloads.Workload package_kind Snippet"),
    },
    Row {
        what: "the argv of the snippet's one process",
        runs: Runs::Yes("cloud.workloads.Process.command"),
    },
    Row {
        what: "the environment of the snippet's one process",
        runs: Runs::Yes("cloud.workloads.Process.environment"),
    },
    Row {
        what: "a scope: the containment of its parts, nothing runs of it",
        runs: Runs::Yes(""),
    },
    Row {
        what: "an external part: never deployed",
        runs: Runs::Yes(""),
    },
    Row {
        what: "an external dependency on the border: nothing to open",
        runs: Runs::Yes(""),
    },
    Row {
        what: "a long-lived service",
        runs: Runs::No("weft_service_unsupported"),
    },
    Row {
        what: "an agent",
        runs: Runs::No("weft_kind_unsupported"),
    },
    Row {
        what: "a frontend",
        runs: Runs::No("weft_kind_unsupported"),
    },
    Row {
        what: "another workload kind",
        runs: Runs::No("weft_kind_unsupported"),
    },
    Row {
        what: "an inbound endpoint",
        runs: Runs::No("weft_network_unsupported"),
    },
    Row {
        what: "an egress destination",
        runs: Runs::No("weft_network_unsupported"),
    },
    Row {
        what: "a network path between parts",
        runs: Runs::No("weft_network_unsupported"),
    },
    Row {
        what: "an ingress on the border",
        runs: Runs::No("weft_network_unsupported"),
    },
    Row {
        what: "a secret at start",
        runs: Runs::No("weft_secret_unsupported"),
    },
    Row {
        what: "a volume",
        runs: Runs::No("weft_volume_unsupported"),
    },
    Row {
        what: "another resource kind",
        runs: Runs::No("weft_kind_unsupported"),
    },
    Row {
        what: "a snippet field weft does not read",
        runs: Runs::No("weft_field_unsupported"),
    },
    Row {
        what: "a snippet without a command (a non-empty list of strings)",
        runs: Runs::No("weft_snippet_command"),
    },
    Row {
        what: "a snippet environment that is not a map of scalars",
        runs: Runs::No("weft_snippet_environment"),
    },
    Row {
        what: "a block weft does not run",
        runs: Runs::No("weft_block_unsupported"),
    },
];
