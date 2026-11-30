---
format: aep.planning-md/3
id: story:ess-runtime-companion
kind: story
status: implemented
title: Parts beside an ess_system runtime share its pod, Service and network rules
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T00:19:59Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T00:19:59Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T02:04:37Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":2}}}
---
## Outcome

An `ess_system` part can run helper processes in its runtime's pod, receive the runtime's events
on loopback, and serve their own ports to the rest of the architecture, so a consumer that renders
such a component with `generate kubernetes` no longer patches the manifests by hand.

Found 2026-11-29 by a consumer that renders a component made of an ESS runtime and helper
processes to Kubernetes and today adds the helpers, the event delivery and their Services to the
rendered manifests by hand.

## Acceptance

- An architecture part can be placed beside an `ess_system` part (one field naming that part);
  `generate kubernetes` writes it as a further container of the runtime's Deployment, with its
  image from the binding as for any workload, its environment, arguments, secret files and
  probes; a part placed beside anything other than an `ess_system` part, beside a part that is
  itself beside another, or beside an external part is refused by name.
- The `ess_runtime` contract states event delivery as an optional field `events`: the runtime
  POSTs each published event it is told to deliver, one event per request, to one loopback URL;
  the body is one JSON object with `format` (the runtime's name for the body's version), `event`
  (qualified name), `component`, `log`, `position` and `fields`; any 2xx is success and the body
  is not read; a timeout, a failed connection or another status is retried without end, later
  events of that component waiting behind it (commit order per component); writes are not held
  back; delivery is at least once and a consumer de-duplicates on `component`, `log` and
  `position`; delivery needs the component's state to be durable.
- The binding's `ess_runtime.<part>.events: {to: {part, port, path?}, events: [<qualified name>] | "*", timeout_ms?}`
  names the consumer: a part beside that runtime and one of its ports bound to loopback. The
  Deployment carries `CLOUDSPEC_ESS_EVENTS_URL` (`http://127.0.0.1:<port><path>`),
  `CLOUDSPEC_ESS_EVENTS` (the names joined by commas, or `*`) and, when given,
  `CLOUDSPEC_ESS_EVENTS_TIMEOUT_MS` (1-30000). Refused by name: a consumer not beside that
  runtime, a port not bound to loopback or not served by it, an empty event list, a name the
  system does not publish, a timeout outside 1-30000, and an `events` entry for a runtime whose
  state the generated manifests do not keep durable (if the form has no durable state today, the
  refusal says so and the coverage names it).
- A port the beside part serves on every address is carried by the Service of the runtime's
  part (a further port, named after the part and the port), and links to that port allow it in
  the NetworkPolicy; a port bound to loopback gets no Service port and no rule.
- Goldens of an architecture with one beside part show the two containers, the event environment
  and the Service port; the coverage names what has no form.
- Made-up names only; no product, header or event name of a real runtime appears.
- Network: the `egress` entries of a part beside the runtime, and its ports served on every address (`bind: all` or no bind), are rules of the NetworkPolicy of the runtime's unit (`allow-<unit>`), since they share its pods; an `ess_system` part itself takes `egress` entries (today `unknown_field`) with the same meaning as on a workload. Found 2026-11-30 by the same consumer: its companions talk to peers outside the architecture and it keeps a hand-written NetworkPolicy.
