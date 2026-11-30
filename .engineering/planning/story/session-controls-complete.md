---
format: aep.planning-md/3
id: story:session-controls-complete
kind: story
status: implemented
title: A session port names every control a contact-handling service uses, and the block it runs over
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T11:14:40Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T11:14:40Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T11:14:40Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A session port can name every control command a contact-handling service uses on a live session,
and a session port on a service contract names the session block it runs over, so the binding
check holds the transport to both instead of the translator writing them as loss.

Reported 2026-11-30 by an adopter moving its service contracts into a repository of their own,
checked against 27da731: six commands have no control name, and a session port on a service
contract is checked against no transport.

## Acceptance

- The control names of a media session add `resume` (off hold), `record_start`, `record_stop`,
  `bridge`, `add_party`, `remove_party` and `set_variable`; both media transports (`sip+rtp`,
  `media_bridge`) carry them. A text session adds `typing`; the `websocket` transport carries it.
- A session port whose contract is a service contract may name its block (`over: media_session`,
  `text_session` or `request_session`); the check then refuses a transport that does not offer
  that block, as it does for a port on the block itself. A name outside the three blocks is
  refused by name; a port on a layer 0 block that names another block is refused by name. A port
  that names no block is checked as today.
- Tests: one per new control (carried by its transports, refused on one that lacks it); a service
  contract port over `media_session` bound to `websocket` refused; each new refusal; the broken
  architectures under `architectures/broken/` gain one each.
- `docs/layers/runtimes.md`, `docs/layers/workload-ports.md` and `docs/layers/protocols.md` list
  the controls and the `over` field; the format table and `format.json` follow.
