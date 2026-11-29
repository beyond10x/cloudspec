---
format: aep.planning-md/3
id: story:providers-register
kind: story
status: implemented
title: An operator activates a provider that contributes credentials or offerings
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T10:01:46Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T10:01:46Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T10:01:46Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

An operator activates a provider at run time with a secret reference, and what it contributes
appears where architectures use it: hosted model endpoints as offerings of `model_endpoint`, or
credentials as members of a credential pool. No provider or product is named in the specification.

## Acceptance

- A provider entity: `provider_id`, a name, `contributes` (a non-empty list of `machines`,
  `offerings`, `credentials`), `secret` (a secret name, never a value), and the states Registered,
  Ready, Failing, Retired with a reason. Commands: RegisterProvider, VerifyProvider (Registered or
  Failing -> Ready), RecordProviderFailing (Ready -> Failing, reason), RetireProvider; each
  refusal by name; scenarios for each outcome.
- A provider of `credentials` adds credential pool members: `AddMember` takes an optional
  `provider_id`, refused unless that provider is Ready and contributes `credentials`; retiring the
  provider retires its members (or an OPEN names the ESS story when one command cannot).
- A provider of `offerings` publishes an offering of a contract (`model_endpoint` first) with its
  models; an offering is refused unless its provider is Ready and contributes `offerings`; an
  architecture's `model_endpoint` need can bind to such an offering by contract.
- `machines` is declared and its placement work stays with story:providers-contribute (OPEN).
- Docs: the services page describes the two paths for models (an offering behind the gateway, or a
  credential pool in front of it) and how an operator activates a provider.
