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
pub const RUN_AS_NOT_DEPLOYER: usize = 62;
pub const PRIVILEGED_PRESTART: usize = 63;
pub const SERVED_PORT: usize = 64;
pub const SOCKET_SERVED: usize = 65;
pub const ACTIVATION_NONE: usize = 66;
pub const SOCKET_ACTIVATED: usize = 67;
pub const LINK_CARRIED: usize = 68;
pub const EGRESS_CLAIM: usize = 69;
pub const EGRESS_LINK: usize = 70;
pub const EGRESS_LINK_MISSING: usize = 71;
pub const EGRESS_UNREADABLE: usize = 72;
pub const DATA_LINK_PORT: usize = 73;
pub const STOP_UNKEPT: usize = 74;
pub const ESS_SYSTEM: usize = 75;
pub const SCOPE_POOLS: usize = 76;
pub const OPEN_FILES: usize = 77;
pub const UPGRADE: usize = 78;
pub const CHECK_READY: usize = 79;
pub const CHECK_UNRUN: usize = 80;
pub const ENVIRONMENT_FILE_INSTANCE: usize = 81;
pub const DEVICE: usize = 82;
pub const SECRET_ENVIRONMENT_CONTAINER: usize = 83;
pub const SECRET_ENVIRONMENT_KEY: usize = 84;
pub const PORT_ADDRESS: usize = 85;
pub const EXTERNAL_PORT: usize = 86;
pub const NODE_APART_ONE_HOST: usize = 87;

pub const TABLE: [Row; 88] = [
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
        what: "an inbound endpoint weft does not serve (a bare port number, a UDP port or range, a published number, a port of a container workload)",
        runs: Runs::No("weft_network_unsupported"),
    },
    Row {
        what: "a contract port of a workload: an in port, served at its address on the formation's network; an out port no link names as its from_port",
        runs: Runs::No("weft_network_unsupported"),
    },
    Row {
        what: "a unix socket or FIFO port on the host, of a container workload (service, agent)",
        runs: Runs::No("weft_socket_unsupported"),
    },
    Row {
        what: "an egress destination of a container workload (service, agent)",
        runs: Runs::No("weft_network_unsupported"),
    },
    Row {
        what: "a network path between parts that no served port carries: no port its to_port names on the target, no TCP port of its protocol and no only TCP port on its serving end (weft answers 422 LinkPortNotServed)",
        runs: Runs::No("weft_link_port_not_served"),
    },
    Row {
        what: "a data set moved over a link: weft records the link on the port that carries it and moves no data",
        runs: Runs::Loss,
    },
    Row {
        what: "an ingress on the border: weft puts the part on the formation's border (AddToBorder) and adds no route",
        runs: Runs::Yes("cloud.architecture.Formation border (AddToBorder)"),
    },
    Row {
        what: "an endpoint of the edge",
        runs: Runs::No("weft_network_unsupported"),
    },
    Row {
        what: "a secret with every key at start (secrets): the runtime must serve each key as one grant of that key to one variable or file (cloud.secrets.SecretGrant key), and weft grants one value to one variable",
        runs: Runs::No("weft_secret_keys_unsupported"),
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
        what: "a parity of facts between scopes: weft places a process of a named scope, not per another scope, only on nodes whose named facts equal those of the other scopes' nodes (a mismatch is ParityMismatch at placement)",
        runs: Runs::Yes("cloud.workloads.DaemonSettings.node_selector weft.parity/<n>"),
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
        what: "the activation of a unix socket or FIFO port that weft does not take: socket (weft makes no socket for a process), or any activation on a container workload",
        runs: Runs::No("weft_socket_activation_unsupported"),
    },
    Row {
        what: "a path in the deploying user's runtime directory or home where weft does not write it (a prestart word, a path of a container workload)",
        runs: Runs::No("weft_deployer_path_unsupported"),
    },
    Row {
        what: "the text variables of a host process's environment",
        runs: Runs::Yes("cloud.workloads.Process.environment"),
    },
    Row {
        what: "ceilings of a host process (limits): weft writes cpu_millis and memory_mib into its cgroup right after the start",
        runs: Runs::Yes("cloud.workloads.Workload.limits: cpu.max and memory.max of its cgroup"),
    },
    Row {
        what: "the CPU share of a host process (priority)",
        runs: Runs::Yes("cloud.workloads.Workload.process_priority: cpu.weight of its cgroup"),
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
        what: "a file of the host read into a process's environment: the node reads it before each start, in order, a missing required file failing the start",
        runs: Runs::Yes("cloud.workloads.Workload.environment_files"),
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
        what: "a reload to a new process ID (new_pid: true): the node signals the process and keeps its process ID (weft answers 422 ReloadNewPidUnsupported)",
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
        what: "a variable of a host process's environment from a secret: a grant of the secret to the part (grants), its key the variable's name and the variable its target, which the runtime writes at each start into a file of its own, mode 0600, read after every environment file and removed when the process ends",
        runs: Runs::Yes("cloud.secrets.SecretGrant mode EnvVar"),
    },
    Row {
        what: "a secret mounted as a file",
        runs: Runs::No("weft_secret_file_unsupported"),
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
        what: "a host process with a secret weft does not deliver to it, an entry of secrets or a secret file (weft grants a secret as a variable alone, and would run it without the secret)",
        runs: Runs::No("weft_process_secret_unsupported"),
    },
    Row {
        what: "a host process whose prestart names ${home}, ${runtime_dir} or ${instance}, or whose host directory names ${instance} (weft does not resolve it there)",
        runs: Runs::No("weft_process_placeholder_unsupported"),
    },
    Row {
        what: "the host user a host process runs as: the deployer",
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
        what: "a host process carrying a field weft does not apply whose loss changes what it does (a reload to a new process ID, a required environment file weft does not read at its path)",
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
        what: "a host process run as a named host user other than the deployer (weft refuses it at start today: NotServed run_as)",
        runs: Runs::No("weft_run_as_not_deployer"),
    },
    Row {
        what: "a host process with a privileged prestart step (weft refuses it at start today: NotServed prestart.privileged)",
        runs: Runs::No("weft_privileged_prestart"),
    },
    Row {
        what: "a TCP port a host process serves, with its bind (loopback or all) and protocol",
        runs: Runs::Yes("cloud.workloads.Workload.ports: a ServedPort weft observes on the node"),
    },
    Row {
        what: "a unix socket or FIFO a host process serves at its path",
        runs: Runs::Yes("cloud.workloads.Workload.ports: a ServedPort weft observes on the node"),
    },
    Row {
        what: "a unix socket or FIFO the process creates itself (activation none)",
        runs: Runs::Yes("cloud.workloads.ServedPort.activation None"),
    },
    Row {
        what: "a host process with a socket-activated port: it expects the socket handed over (weft answers 422 SocketActivationUnsupported)",
        runs: Runs::No("weft_socket_activation_unsupported"),
    },
    Row {
        what: "a link carried by a port its serving end serves (to_port, else the TCP port of its protocol, else the only TCP port)",
        runs: Runs::Yes("cloud.architecture.Link on the port that carries it"),
    },
    Row {
        what: "an egress destination <host>:<port> of a host process, declared as an egress claim (nothing enforces it under isolation none)",
        runs: Runs::Yes("cloud.claims.Claim class egress"),
    },
    Row {
        what: "an egress of a host process through a link of the architecture",
        runs: Runs::Yes("cloud.architecture.Link the egress names"),
    },
    Row {
        what: "an egress naming a part without a link, or a link the architecture does not have (weft answers 422 EgressLinkMissing)",
        runs: Runs::No("weft_egress_link_missing"),
    },
    Row {
        what: "an egress whose name is no <host>:<port> and that names no link (weft answers 422 EgressUnreadable)",
        runs: Runs::No("weft_egress_unreadable"),
    },
    Row {
        what: "a data link no served port carries: weft moves a data link over a port its serving end serves and has no port per protocol (weft answers 422 LinkPortNotServed)",
        runs: Runs::No("weft_data_link_port"),
    },
    Row {
        what: "a stop of a host process weft does not keep: kill main, the main process alone (weft refuses it at start today: NotServed stop.kill)",
        runs: Runs::No("weft_stop_unsupported"),
    },
    Row {
        what: "an ESS system run by the runtime bound to its need on ess_runtime",
        runs: Runs::No("weft_ess_system_unsupported"),
    },
    Row {
        what: "a scope that allows several node pools (placement.pools): weft reads one pool of a scope",
        runs: Runs::No("weft_scope_pools_unsupported"),
    },
    Row {
        what: "the open-file ceiling of a host process (limits.open_files; weft refuses it at start today: NotServed limits.open_files)",
        runs: Runs::No("weft_open_files_unsupported"),
    },
    Row {
        what: "the upgrade of a host process: restart, or a reload by its signal that keeps its process ID",
        runs: Runs::Yes("cloud.workloads.Workload.upgrade"),
    },
    Row {
        what: "a ready check of kind exec of a host process: the node runs its command",
        runs: Runs::Yes("cloud.workloads.Process.checks: a Ready check of kind Command the node runs"),
    },
    Row {
        what: "a check of a host process the node does not run: one not named ready, or of a kind other than exec",
        runs: Runs::No("weft_check_unsupported"),
    },
    Row {
        what: "an environment file whose path names ${instance}: weft does not write the instance there",
        runs: Runs::No("weft_instance_unsupported"),
    },
    Row {
        what: "a device a host process asks of its node, passed through: the node reports its devices as inventory and serves them on the port devices",
        runs: Runs::Yes("cloud.inventory.Device"),
    },
    Row {
        what: "a variable of the environment of a container workload (service, agent, frontend) from a secret: weft delivers a secret to a host process alone",
        runs: Runs::No("weft_secret_variable_unsupported"),
    },
    Row {
        what: "a variable of a host process's environment from one key of a secret: the grant names that key (cloud.secrets.SecretGrant key), which the runtime must serve to the variable, and weft's secret holds one value, which the grant delivers whole",
        runs: Runs::Loss,
    },
    Row {
        what: "an out port linked to a contract in port: the variable <PORT>_ADDRESS on the caller",
        runs: Runs::No("weft_network_unsupported"),
    },
    Row {
        what: "an out port linked to an external part: egress to its reach",
        runs: Runs::No("weft_network_unsupported"),
    },
    Row {
        what: "a class of workloads kept on distinct nodes (node.apart) in a scope placed on one host: every workload of the scope runs on that host, so none is kept apart",
        runs: Runs::Loss,
    },
];

/// What weft does without one member of a host process the coverage refuses: weft (a280b18)
/// applies nothing the coverage refuses, members inside a mapped part included.
pub struct Member {
    /// The member, as `docs/layers.md` § 11 names it.
    pub field: &'static str,
    /// `true`: losing the member changes what the part does, so the part is refused as a whole;
    /// `false`: the member is refused and the part maps with loss.
    pub part: bool,
    /// What is lost, in the member's note.
    pub lost: &'static str,
}

/// The decision for each member weft does not apply, held to the table of `docs/layers.md` § 11.
pub const MEMBERS: [Member; 15] = [
    Member {
        field: "limits.open_files",
        part: false,
        lost: "weft starts it without the open-file ceiling: it runs with the node's default",
    },
    Member {
        field: "upgrade.reload.new_pid (true)",
        part: true,
        lost: "the hand-over to a successor process: the node keeps following the first process ID",
    },
    Member {
        field: "stop.kill (main)",
        part: false,
        lost: "the kill of the main process alone: weft kills the whole group",
    },
    Member {
        field: "checks (not ready, or of a kind other than exec)",
        part: false,
        lost: "the check: the node never runs it",
    },
    Member {
        field: "environment_files (optional, path naming ${instance})",
        part: false,
        lost: "the variables of the file: it starts as when the file is missing",
    },
    Member {
        field: "environment_files (required, path naming ${instance})",
        part: true,
        lost: "variables the command reads from the file",
    },
    Member {
        field: "ports (not served)",
        part: false,
        lost: "weft does not observe the port; the process still binds it",
    },
    Member {
        field: "egress (unreadable, or naming no link)",
        part: false,
        lost: "the egress claim; nothing enforces egress under isolation none",
    },
    Member {
        field: "ports (activation: socket)",
        part: true,
        lost: "the socket handed over at start",
    },
    Member {
        field: "volumes (mount not same)",
        part: true,
        lost: "the directory at the path the process reads",
    },
    Member {
        field: "secrets (every key of a secret)",
        part: true,
        lost: "every key of the secret the program reads",
    },
    Member {
        field: "secret_files",
        part: true,
        lost: "the file the program reads the secret from",
    },
    Member {
        field: "prestart (privileged)",
        part: true,
        lost: "the privileged setup before the start",
    },
    Member {
        field: "prestart (a placeholder weft does not resolve)",
        part: true,
        lost: "a setup step on the path it names",
    },
    Member {
        field: "run_as (a named user)",
        part: true,
        lost: "the host user the process runs as",
    },
];

/// The decision for the member `field` of [`MEMBERS`].
///
/// # Panics
///
/// When [`MEMBERS`] has no such member: a generator bug, caught by the tests.
pub fn member(field: &str) -> &'static Member {
    MEMBERS
        .iter()
        .find(|m| m.field == field)
        .unwrap_or_else(|| panic!("no member {field} in MEMBERS"))
}
