---
format: aep.planning-md/3
id: story:ess-trusted-caller-identity
kind: story
status: implemented
title: An ess_system runtime learns its caller from the trusted proxy
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T20:43:21Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T20:43:22Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T20:43:22Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A runtime of an `ess_system` part learns who calls it, not only that the call came through the
trusted proxy: the proxy sends the caller as a JSON header beside the shared secret, in the form
the `ess_runtime` contract states, so the system's guards can read the caller's actor and
attributes.

Found 2026-11-29 by the maintainers of a runtime that serves ESS systems: its trusted-caller mode
takes two headers (the caller as JSON and the shared secret), while cloudspec's Kubernetes form
(`story:ess-system-kubernetes-form`) defined one header carrying the secret and no caller.

## Acceptance

- The `ess_runtime` contract states the trusted-caller protocol: a caller header holding one JSON
  object `{"actor": "<qualified actor>", "caller": {<attribute>: <value>}}` (`actor` required, a
  qualified actor the system declares; `caller` optional, keyed by that actor's declared
  attributes with values of their declared types; no other member; no member twice), a secret
  header holding the shared secret, a call without both refused with no write, and the proxy in
  front stripping both headers from client requests.
- The binding's `trusted_caller` is `{caller_header, secret_header, secret, key?}`; the earlier
  `header` field is refused by name with the new fields in the message (`ess_trusted_caller_unbound`).
- The Deployment's environment carries `CLOUDSPEC_ESS_CALLER_HEADER`,
  `CLOUDSPEC_ESS_SECRET_HEADER` and `CLOUDSPEC_ESS_TRUSTED_CALLER_TOKEN` (the secret value by
  `secretKeyRef`); `CLOUDSPEC_ESS_TRUSTED_CALLER_HEADER` is gone.
- The coverage says the manifests contain no proxy and that what fronts the runtime must strip
  and set both headers; docs/layers/runtimes.md shows the JSON form with a made-up example.
- Goldens and tests move with it; no product, header or actor name of a real runtime appears.
