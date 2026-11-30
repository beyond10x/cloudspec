# Secrets

A secret is a named value a workload reads at run time: a password, a token, a private key. An
architecture names a secret and never holds its value. The values live in a backend that the
layer-6 block `secrets` (`blocks/6-platform/secrets.yaml`, domain `cloud.secrets`) declares. A
generate target delivers each value to the process that may read it, and writes no value into
the files it generates.

This page covers two things: how an architecture uses a secret, and the life of a secret in the
block. The field reference is in
[Environment, arguments and secret files](layers/workloads.md#environment-arguments-and-secret-files).

## In an architecture

A workload names a secret in three ways:

| field | what the program gets | example |
|---|---|---|
| `secrets` | every key of the secret, in the target's own form | `secrets: [pool-db-password]` |
| `environment` | one key as an environment variable | `API_TOKEN: {secret: api-token}` |
| `secret_files` | one key as a file (`key`), or every key as files of a directory | `{secret: tls, key: tls.crt, path: /etc/api/tls.crt}` |

`cloudspec check` holds these references to the block's rules:

| rule | refuses | broken example |
|---|---|---|
| `secret_name_form` | a secret name that is no DNS label: anything other than 1 to 63 lower-case letters, digits and `-`, or a name with `-` at either end | `secret: TLS_CERT` |
| `secret_key_form` | a key that is no single file name: anything other than 1 to 253 letters, digits, `-`, `_` and `.`, or the key `.` or `..` | `key: ../tls.key` |
| `secret_file_path_not_admitted` | a secret file path outside the admitted paths: an empty, `.` or `..` segment, a character other than letters, digits, `.`, `_` and `-`, the path `/`, or a path in `/proc`, `/sys`, `/dev` or `/run/credentials` | `path: /proc/api/tls` |
| `secret_file_relative` | a relative secret file path | `path: tls` |
| `secret_file_path_twice` | two secret files of one workload on one path | |

Each rule has its broken architecture under `architectures/broken/` and its row in
[the rules of the check](cli.md#rules-of-the-check). A secret is never a configuration value: an
`ess_system` that holds one in its configuration is refused (`ess_configuration_secret`).
`cloudspec translate kubernetes` writes a Secret name of the manifests that is no DNS label under
a label derived from it ([Secret names](layers/kubernetes-manifests.md#secret-names)).

### Delivery per target

| target | `secrets` | `environment` from a secret | `secret_files` with `key` | `secret_files` without `key` |
|---|---|---|---|---|
| Kubernetes | `envFrom` `secretRef` (none when a secret file of the part names the same secret) | `env[].valueFrom.secretKeyRef` | a `secret` volume, `items` and `subPath`, read-only | a `secret` volume at `path`, read-only |
| systemd | `LoadCredential=<secret>:%t/credstore/<secret>`, each key a file `$CREDENTIALS_DIRECTORY/<secret>_<key>` (a loss: files, not variables) | refused, `environment_secret_no_systemd_form` | `LoadCredential=<secret>_<key>:%t/credstore/<secret>/<key>` and `BindReadOnlyPaths=%d/<secret>_<key>:<path>` | refused, `secret_file_no_systemd_form` |
| weft | refused, `weft_secret_keys_unsupported` | on a process, a grant of the secret to the part, the variable its target (with `key`, mapped with loss); on a service or an agent refused, `weft_secret_variable_unsupported` | refused, `weft_secret_file_unsupported` | refused, `weft_secret_file_unsupported` |

Kubernetes writes no Secret object. The coverage names each Secret, and each key of it, that the
cluster must hold before the roll.

On systemd the port `secret-store` is served by the host's credential store. A runtime that
serves the port fills the store before the unit starts. A system unit reads the store at
`/run/credstore` and a user unit at `$XDG_RUNTIME_DIR/credstore`. Each key is one file,
`<secret>/<key>`. `LoadCredential=` with an absolute path fails the start when the file is
missing, so a unit never runs without its secret. No unit carries `SetCredential=`, and no value
is written into a unit.

systemd gives a credential to a process as a file under `$CREDENTIALS_DIRECTORY`, never as a
variable. For that reason a variable from a secret stays refused: give the program the key as a
secret file instead. A directory of every key has no form either, because a loaded credential
directory becomes one file per key, named `<secret>_<key>`, not a directory at `path`.

The one gap: `BindReadOnlyPaths=` from `%d` passes `systemd-analyze verify`, but has not been run
on a live host. A user unit needs user namespaces for it.

`architectures/host-secrets.yaml` is the example: a system daemon and a user daemon that read
secrets. Its units are in `fixtures/systemd/host-secrets/build-node/`.

On weft the port `secret-store` is served by the runtime's own secret store. The operator enters
a value under the secret's name, and the runtime delivers it to the parts it is granted to; no
value is written into the submission. Each variable of a host process from a secret becomes one
grant on its part in the submission, `{secret, key, mode: EnvVar, target, pin: Latest}`: the
secret by its name, the key the variable names (the variable's name when it names none), the
variable as the target, the latest version. The variable leaves the part's
`environment`. When the process starts, the runtime writes the value into a file of its own,
mode 0600, read after every environment file of the part, and removes the file when the process
ends ([Programs](layers/hosts.md#programs)). weft's secret holds one value, so a variable that
names a `key` maps with loss: the grant names the key, and weft delivers the whole value. A secret file and an entry of
`secrets` have no form on weft, and a process that has either is refused as a whole. What the
runtime must serve to take them is the block's grant: one key of a secret granted to one
variable or file (`cloud.secrets.SecretGrant.key`), one grant per key.
`fixtures/weft/model-gateway-host-secrets.yaml` is the example: the credential of each member of
the pool reaches the gateway as a variable from a secret.

## The life of a secret

The block declares each step as a command, each with a scenario for every outcome
(`blocks/scenarios/secrets-*.yaml`).

| step | command | actor | rule |
|---|---|---|---|
| register a backend | `RegisterSecretBackend` | cluster operator | the cluster's store or an external vault. The vault's `address` is a locator only: the runtime that serves `secret-store` reaches the vault with credentials of its own, outside the specification |
| create | `CreateSecret` | client | a DNS label, unique among the active secrets of its scope. The backend is named and active: there is no default backend |
| write a value | `AddSecretVersion` | client | a map from key to text with at least one entry, written as `keys` and, in the same order, `values`. Each key is one file name (the form of `secret_key_form`) and named once; each value is 1 to 65536 bytes of text. A binary value is written as base64 by its writer and decoded by its reader. A version never changes; it lists its keys, and no value is ever returned |
| grant | `GrantSecret` | client | one key of the secret to one workload identity, one version or `latest`, as a file at an admitted path or as a variable with a variable name. The version it delivers holds the key: the pinned one, or the newest when there is one |
| revoke | `RevokeSecretGrant` | client | an instance that starts after it gets nothing. A running instance keeps the value until it stops |
| grant as the platform | `GrantPlatformSecret` | control plane | a Platform secret by its name, its key `value`, to a part of the platform, following `latest`, under the identity the caller names; the rules of `GrantSecret` for a Platform secret. Run by a level step, never by a client (§ A member's secret) |
| revoke as the platform | `RevokePlatformGrant` | control plane | a grant of a Platform secret only; any other grant answers like a missing one |
| rotate | `AddSecretVersion`, then `SetVersionDeadline` on the old version | client | a grant that follows `latest` delivers the new value to every instance that starts after it. The new value keeps every key such a grant names. A running instance is not restarted |
| deadline | `DisableDueVersion` | control plane | once a version's deadline has passed, the version is disabled |
| disable | `DisableSecretVersion` | client | delivery of that version stops at once. A disabled version is never enabled again |
| destroy a value | `DestroySecretVersion` | client | the version must be disabled first; the backend removes the value |
| move | `MoveSecret` | client | to another active backend. The next version is written there. Old versions stay in their own backend until they are destroyed: values are never copied between backends |
| delete | `DeleteSecret` | client | only when no active grant names the secret. The backend destroys every version's value, and the name is free again |
| retire a backend | `RetireSecretBackend` | cluster operator | only when no active secret names it and none of its versions is left to destroy. A retired backend takes no new or moved secret |

`latest` means the newest version. When the newest version is disabled, a grant that follows
`latest` is refused. It is not served an older value.

A secret holds the keys an architecture names. One version holds every key, so a certificate and
its private key rotate together, and each grant delivers one key to one file or variable. A
secret that holds one credential, such as a provider's token, holds it under the key `value`, the
key the platform grants (§ A member's secret). `AddSecretVersion` refuses, by name:

| outcome | refuses |
|---|---|
| `empty-map` | a value with no key |
| `keys-values-mismatch` | a number of keys other than the number of values |
| `key-not-admitted` | a key outside the form of `secret_key_form` |
| `key-twice` | a key named twice |
| `empty-value`, `value-too-large` | an empty value, or one over 65536 bytes, under any key |
| `too-many-keys` | more than 64 keys |
| `values-too-large` | values over 983040 bytes (960 KiB) together |
| `granted-key-missing` | a value without a key that an active grant following `latest` delivers |

The two bounds keep a version within one secret object of its target. The smallest such object
is 1 MiB: a Kubernetes Secret, or the credentials of one systemd unit. 960 KiB of values leaves
64 KiB for the keys (64 keys of at most 253 bytes each, under 16 KiB) and the object's own data.
ESS cannot sum a list in a guard, so `values-too-large` is decided by the runtime that stores the
value. The specification names it as an external outcome.

`GrantSecret` refuses a key outside the form (`key-not-admitted`), and a key the version it
delivers lacks: the pinned version (`key-not-in-pinned`), or the newest one (`key-not-in-latest`).
A secret with no version yet takes a grant of any key in the form; its first value then holds that
key. The event of a grant, `SecretGranted`, names the key (`key`). An event emitted before keys
existed has no key and reads as before; its grant delivered the key `value`. A version stored before keys existed holds one value, and a runtime carries it over under
the key `value`, as it carries a grant stored before keys over as a grant of that key.

A secret of the platform itself, such as a provider's token (a model credential, a cloud machine
account), has scope `Platform`. It lives in the platform's scope, where only the cluster operator
acts. The platform's scope is marked by its field `platform` (`cloud.scope.Scope.platform`), not by
its name: the cluster operator sets it when it opens the scope (`OpenScope` with `platform: true`),
it never changes, and `OpenScope` refuses a second one while one is open (`platform-taken`,
`cloud.scope.PlatformScopeTaken`). A scope opened before the field existed has none and is not
marked. Only the cluster operator opens scopes, so a client cannot mark one. The operator creates
a Platform secret, adds and rotates its versions, grants it and revokes its grants.
`CreateSecret` refuses scope `Platform` in every scope that is not marked (`not-platform-scope`),
so a client cannot create one in its own scope, whatever its scope is named, and every other
command answers a client of another scope as if the secret did not exist.
A grant of it reaches only a part of the platform: a defined workload of the platform's scope that
holds the workload identity (`grantee-not-platform-part`). The identity's text decides nothing,
so a workload of a scope named `platform` that is not marked is refused. The workload is defined
before the grant. A provider's `secret` (`cloud.providers.Provider.secret`) and the member of a
credential pool (`cloud.credentials.Member.secret`) name such a secret.

A secret a provider creates and owns names that provider in its field `managed_by`
(`cloud.secrets.Secret.managed_by`, a name). `CreateSecret` takes it as an optional input and
sets it, and no other command changes it. Absent means not managed: a person made the secret, and
a secret created before the field existed reads the same. The view `Secrets` shows it, so a
console can hide the managed secrets by default. The scenarios are
`secrets-create-managed-by.yaml` and `secrets-create-not-managed.yaml`.

### A member's secret

A member of the credential pool names its Platform secret, and the members a provider contributes
come and go while the pool runs, so no architecture part and no binding names their secrets. The
platform grants them:

1. The cluster operator adds the member (`AddMember`) and names, once per member and part, the
   part of the platform that holds the pool's sessions and forwards with the member's credential,
   how that part takes a secret (`File` or `EnvVar`) and where, and the identity of the grant to
   write (`DeliverMemberSecret`). The target is derived from the member id: as a file
   `/etc/credential-pool/members/<member id>`, as a variable `CREDENTIAL_` and the 32 hex digits
   of the member id upper-case, without `-`. The record names the key the grant delivers
   (`MemberDelivery.key`), always `value`, the key `GrantPlatformSecret` grants; a record stored
   before keys has none and names the same key. `DeliverMemberSecret` refuses a secret that is
   not an active Platform secret of the platform's scope (`secret-not-platform`), a part that is
   not a defined workload of that scope (`grantee-not-platform-part`), a secret whose latest
   version holds no key `value` (`key-not-in-latest`), and a target the grant would refuse.
2. While the member is `Active` and its provider, when it has one, is `Ready`, a level step of
   component `credential-pool` sends `GrantPlatformSecret` as the control plane: the grant
   follows `latest`, so a replaced value reaches the part at its next start. A member of a
   provider that is not `Ready` waits for its grant until the provider is verified again.
3. A `Rejected` member keeps its grant, so the replaced secret reaches the part once the member
   is reinstated. Once the member is `Retired`, a second level step sends `RevokePlatformGrant`.

No client grants or revokes a member's secret, and `generate weft` writes no grant for one: a
grant in a weft submission comes from a variable of a host process alone. The steps are in
[Level steps](layers/runtime-ports.md#level-steps); the scenarios are
`blocks/scenarios/credentials-step-*grant*.yaml`, `credentials-deliver-member-secret-*.yaml` and
`secrets-platform-grant-by-platform-not-platform-secret.yaml`.

A compromised value is answered without deleting the secret:

1. Write the new value (`AddSecretVersion`).
2. Disable the compromised version (`DisableSecretVersion`).
3. Destroy it (`DestroySecretVersion`).
4. Restart the instances that hold the old value.

## Open for the owner

Two choices change the architecture. The block keeps each one as `OPEN (owner)`, with the
options and a recommendation:

- Backends: A, per cluster, registered by the operator (recommended until a scope needs its own
  vault); B, a scope may bring its own vault.
- Grants: A, each grant written by a client; B, derived from the secrets a revision's architecture
  names when it applies (recommended).
