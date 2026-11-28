//! What weft runs today: one row per construct of an architecture, mapped (`Runs::Yes`, with the
//! weft construct it becomes) or refused by name (`Runs::No`). The generator decides by this table
//! alone, so it shrinks as weft grows. A refused entry's note is [`NOT_YET`], the row's `what`
//! and the name of the object. The architecture check runs first, so a block, a kind or a field
//! the format does not know never reaches the table.

pub const NOT_YET: &str = "weft does not run this yet";

pub enum Runs {
    Yes(&'static str),
    No(&'static str),
    /// Mapped with loss: weft runs the object and drops what the row names.
    Loss,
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
pub const PROCESS: usize = 9;
pub const PORT: usize = 10;
pub const CONTRACT_PORT: usize = 11;
pub const SOCKET: usize = 12;
pub const EGRESS: usize = 13;
pub const LINK: usize = 14;
pub const DATA_LINK: usize = 15;
pub const BORDER_INGRESS: usize = 16;
pub const ENDPOINT: usize = 17;
pub const SECRET: usize = 18;
pub const VOLUME: usize = 19;
pub const HOST_PATH: usize = 20;
pub const PLACEMENT: usize = 21;
pub const PARITY: usize = 22;
pub const SHAPE: usize = 23;
pub const COMMAND_MISSING: usize = 24;
pub const ENVIRONMENT_INVALID: usize = 25;
pub const OTHER_BLOCK: usize = 26;
pub const SOCKET_ACTIVATION: usize = 27;
pub const DEPLOYER_PATH: usize = 28;
pub const PROCESS_ENVIRONMENT: usize = 29;
pub const LIMITS: usize = 30;
pub const PRIORITY: usize = 31;
pub const STOP: usize = 32;
pub const PRESTART: usize = 33;
pub const RESTART: usize = 34;
pub const ENVIRONMENT_FILES: usize = 35;
pub const PER_PROCESS: usize = 36;
pub const INSTANCE: usize = 37;
pub const NEW_PID: usize = 38;
pub const CONTAINER_ENVIRONMENT: usize = 39;
pub const ARGS: usize = 40;
pub const SECRET_ENVIRONMENT: usize = 41;
pub const SECRET_FILE: usize = 42;
pub const SCRATCH: usize = 43;
pub const HOST_NETWORK: usize = 44;
pub const RUN_AS_MISSING: usize = 45;
pub const PROCESS_ISOLATION: usize = 46;
pub const PROCESS_SHAPE: usize = 47;
pub const PROCESS_COMMAND_MISSING: usize = 48;
pub const PROCESS_SECRET: usize = 49;
pub const PROCESS_PLACEHOLDER: usize = 50;
pub const RUN_AS: usize = 51;
pub const PROCESS_COMMAND: usize = 52;
pub const LEASE: usize = 53;
pub const PER_UNPLACED: usize = 54;
pub const PROCESS_FIELDS: usize = 55;
pub const INSTANCE_MAPPED: usize = 56;
pub const SNIPPET_PLACED: usize = 57;
pub const HOST_PATH_MAPPED: usize = 58;
pub const MOUNT_NOT_SAME: usize = 59;
pub const DEPLOYER_PATH_MAPPED: usize = 60;
pub const DEPLOYER_UNRESOLVED: usize = 61;
pub const DATA_LINK_PORT: usize = 62;
pub const ESS_SYSTEM: usize = 63;
pub const SCOPE_POOLS: usize = 64;

pub const TABLE: [Row; 65] = [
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
        what: "a program run on its scope's host",
        runs: Runs::Yes(
            "cloud.workloads.Workload package_kind Process, shape Daemon, isolation None",
        ),
    },
    Row {
        what: "an inbound endpoint",
        runs: Runs::No("weft_network_unsupported"),
    },
    Row {
        what: "a contract port of a workload",
        runs: Runs::No("weft_network_unsupported"),
    },
    Row {
        what: "a unix socket or FIFO port on the host",
        runs: Runs::No("weft_socket_unsupported"),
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
        what: "a data set moved over a link: weft records the link and moves no data",
        runs: Runs::Loss,
    },
    Row {
        what: "an ingress on the border",
        runs: Runs::No("weft_network_unsupported"),
    },
    Row {
        what: "an endpoint of the edge",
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
        what: "a host directory mounted into a container workload (service, agent)",
        runs: Runs::No("weft_host_path_unsupported"),
    },
    Row {
        what: "a scope placed on a named host or on the nodes of a pool",
        runs: Runs::Yes(
            "cloud.workloads.DaemonSettings.node_selector weft.placement/host or weft.placement/pool",
        ),
    },
    Row {
        what: "a parity of facts between scopes",
        runs: Runs::No("weft_parity_unsupported"),
    },
    Row {
        what: "a snippet shape other than job",
        runs: Runs::No("weft_shape_unsupported"),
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
    Row {
        what: "the activation of a unix socket or FIFO port",
        runs: Runs::No("weft_socket_activation_unsupported"),
    },
    Row {
        what: "a path in the deploying user's runtime directory or home where weft does not write it (a socket path, a prestart word, an environment file path)",
        runs: Runs::No("weft_deployer_path_unsupported"),
    },
    Row {
        what: "the text variables of a host process's environment",
        runs: Runs::Yes("cloud.workloads.Process.environment"),
    },
    Row {
        what: "ceilings of a host process (limits)",
        runs: Runs::No("weft_limits_unsupported"),
    },
    Row {
        what: "the CPU share of a host process (priority)",
        runs: Runs::No("weft_priority_unsupported"),
    },
    Row {
        what: "the stop of a host process (grace, kill)",
        runs: Runs::Yes("cloud.workloads.Workload.stop"),
    },
    Row {
        what: "a command run before a host process starts (prestart)",
        runs: Runs::Yes("cloud.workloads.Workload.prestart"),
    },
    Row {
        what: "the restart of a host process (policy, delay, exit codes)",
        runs: Runs::Yes("cloud.workloads.Workload.restart"),
    },
    Row {
        what: "a file of the host read into a process's environment",
        runs: Runs::No("weft_environment_files_unsupported"),
    },
    Row {
        what: "a host process per instance of a scope",
        runs: Runs::Yes(
            "cloud.workloads.DaemonSettings.node_selector weft.placement/per-host or weft.placement/per-pool",
        ),
    },
    Row {
        what: "the instance of a scope named in a prestart word or an environment file path",
        runs: Runs::No("weft_instance_unsupported"),
    },
    Row {
        what: "the process ID a reloaded host process continues under",
        runs: Runs::No("weft_new_pid_unsupported"),
    },
    Row {
        what: "the text variables of a container workload's environment (service, agent)",
        runs: Runs::Yes("cloud.workloads.Process.environment"),
    },
    Row {
        what: "the arguments of a container workload (service, agent), its command after the program",
        runs: Runs::Yes("cloud.workloads.Process.command"),
    },
    Row {
        what: "a variable of the environment from a secret",
        runs: Runs::No("weft_secret_unsupported"),
    },
    Row {
        what: "a secret mounted as a file",
        runs: Runs::No("weft_secret_unsupported"),
    },
    Row {
        what: "a writable scratch directory of a workload, no claim behind it",
        runs: Runs::No("weft_scratch_unsupported"),
    },
    Row {
        what: "a workload on its node's own network",
        runs: Runs::No("weft_host_network_unsupported"),
    },
    Row {
        what: "a host process without run_as, the host user it runs as (weft's DefineWorkload answers run-as-missing)",
        runs: Runs::No("weft_run_as_missing"),
    },
    Row {
        what: "a host process under an isolation other than none (weft runs it with none)",
        runs: Runs::No("weft_process_isolation_unsupported"),
    },
    Row {
        what: "a host process of a shape other than daemon (weft supervises it as a Daemon)",
        runs: Runs::No("weft_process_shape_unsupported"),
    },
    Row {
        what: "a host process without a command (a non-empty list of strings)",
        runs: Runs::No("weft_process_command"),
    },
    Row {
        what: "a host process with a variable of its environment from a secret (weft would pass the reference as its text)",
        runs: Runs::No("weft_secret_unsupported"),
    },
    Row {
        what: "a host process whose prestart names ${home}, ${runtime_dir} or ${instance}, or whose host directory names ${instance} (weft does not resolve it there)",
        runs: Runs::No("weft_process_placeholder_unsupported"),
    },
    Row {
        what: "the host user a host process runs as (run_as)",
        runs: Runs::Yes("cloud.workloads.Workload.run_as"),
    },
    Row {
        what: "the argv of a host process",
        runs: Runs::Yes("cloud.workloads.Process.command"),
    },
    Row {
        what: "the lease of a pool's machine: weft runs on the pool's nodes and holds no lease",
        runs: Runs::Loss,
    },
    Row {
        what: "a host process per a scope with no placement (weft answers 422 UnplacedPerScope)",
        runs: Runs::No("weft_per_unplaced"),
    },
    Row {
        what: "a host process carrying a field weft does not apply and would drop",
        runs: Runs::No("weft_process_field_unsupported"),
    },
    Row {
        what: "the instance of a scope named in a word of a host process's command or environment",
        runs: Runs::Yes("cloud.workloads.Process ${instance}: the name of the instance's scope node"),
    },
    Row {
        what: "a snippet in a placed scope (weft runs a snippet's Job on any node)",
        runs: Runs::No("weft_snippet_placement_unsupported"),
    },
    Row {
        what: "a host directory a host process sees at its own path (mount same)",
        runs: Runs::Yes("cloud.workloads.Workload.volumes"),
    },
    Row {
        what: "a host process with a host directory mounted elsewhere than at its own path (weft answers 422 MountNotSame)",
        runs: Runs::No("weft_mount_not_same"),
    },
    Row {
        what: "a word or path of a host process naming ${home} or ${runtime_dir}, written per node at instance creation",
        runs: Runs::Yes(
            "cloud.workloads.Workload.run_as deployer: the home or runtime directory of the node's deploying user",
        ),
    },
    Row {
        what: "a host process that needs the deploying user (run_as deployer, ${home} or ${runtime_dir}) on no one known node: an unplaced scope, or per a scope while its own scope is on no host (weft answers no-deployer)",
        runs: Runs::No("weft_deployer_unresolved"),
    },
    Row {
        what: "a data link whose port weft cannot name (AddLink takes 1 to 65535)",
        runs: Runs::No("weft_data_link_port"),
    },
    Row {
        what: "an ESS system run by the runtime bound to its need on ess_runtime",
        runs: Runs::No("weft_ess_system_unsupported"),
    },
    Row {
        what: "a scope that allows several node pools (placement.pools): weft reads one pool of a scope",
        runs: Runs::No("weft_scope_pools_unsupported"),
    },
];
