---
format: aep.planning-md/3
id: story:translator-keeps-need-constraints
kind: story
status: draft
title: A translator keeps a need's engine constraints and floor from source to architecture
relations:
- serves: vision:cloudspec
- depends_on: story:contract-needs
revision: 1
---
## Outcome

A translator whose source states the engine constraints and the guarantee floor of a contract need
writes them into the architecture unchanged, with no binding, so a need keeps its constraints from
source to runtime.

Split from story contract-needs on 2026-11-30: no inbound source format carries engines or a
floor yet, so the pass-through cannot be tested.

## Acceptance

- Given a source fixture whose need carries engine constraints and a floor, the translated
  architecture holds the same contract, constraints and floor byte for byte, and no binding.
- The coverage entry of the need is `mapped`.
- Starts when a source format (the agent deployment bundle, or another) declares the fields.
