---
format: aep.planning-md/3
id: story:binding-address-resolved-at-apply
kind: story
status: implemented
title: A binding gives a host name the address of the cluster host, resolved at apply time
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T04:02:01Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T04:02:01Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T04:02:01Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A binding can give a host name a stable address without writing a fixed IP: it names a token the
target resolves when the manifests are applied (the address of the host the cluster runs on), so
a host-name egress works on any local cluster without editing the binding per machine.

Found 2026-11-30 by the operations-platform adopter: `network.addresses` accepts only an IP or a
CIDR, and the host's address on a local cluster differs per machine.

## Acceptance

- `network.addresses.<host>` accepts, besides an IP or a CIDR, one named token for the address of
  the host the cluster runs on; any other non-address value is refused by `binding_address_form`
  as today, naming the value and the accepted forms.
- `generate kubernetes` writes for a token an egress rule whose peer is a placeholder in one
  documented form and a file that lists every placeholder with the host name it serves; the
  coverage records the host as mapped with loss: "address resolved at apply time".
- `check kubernetes --binding` accepts the placeholder and refuses manifests in which a
  placeholder is left where an address is required after the documented apply step.
- The apply step that replaces the placeholder is documented beside `network.addresses`; nothing
  generated opens egress to 0.0.0.0/0, with or without the token.
- A test fails when the token yields an open rule or when the placeholder list is missing.
