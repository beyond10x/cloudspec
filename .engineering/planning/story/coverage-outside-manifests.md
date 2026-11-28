---
format: aep.planning-md/3
id: story:coverage-outside-manifests
kind: story
status: implemented
title: The coverage file outside the manifests directory
relations:
- decomposes: epic:realization
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T14:40:08Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T14:40:08Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T14:40:08Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:realization`: the directory `generate kubernetes` writes applies with `kubectl apply -f <dir>` unchanged.

## Context

- The runtime consumer, 2026-11-28 at 721d24d: a service unit rolled on a local cluster from the generated output with no file edited (`check kubernetes --declared` valid, `kubectl diff` of each of the six files exits 0). But `generate kubernetes` writes `coverage.json` beside the manifests, and `kubectl apply -f <dir>` reads `.json` files too: it applies the objects and then exits non-zero ("apiVersion not set, kind not set") on the coverage file.
- `check kubernetes --dir` reads `coverage.json` from the directory (rules `coverage_missing`, `generated_with_refusal`).

## Acceptance

- `generate kubernetes --coverage <path>` writes the coverage there; without the flag the coverage goes to `<out>.coverage.json` beside the output directory, never inside it (or the default stays and is documented as a breaking change avoided; decided in the change and recorded in `docs/layers.md`).
- `check kubernetes --dir <dir> [--coverage <path>]` finds the coverage at the same default; `coverage_missing` names the path it looked at.
- A test runs `generate kubernetes` and then asserts that every file in the output directory is a Kubernetes object (apiVersion and kind present), so `kubectl apply -f <dir>` applies the whole directory.
- A changed claim template of a StatefulSet is not detectable without a previous output; `docs/layers.md` notes that such a change needs the StatefulSet replaced.
