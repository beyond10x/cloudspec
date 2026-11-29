---
format: aep.planning-md/3
id: story:offering-knowledge-and-category
kind: story
status: implemented
title: The catalog offers a knowledge store and every offering has a category
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:34:40Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T23:34:40Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T23:34:41Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The managed-service catalog offers a knowledge store, and every offering carries a category, so a
console or a control plane lists the AI offerings (model endpoints, vector stores, knowledge
stores) apart from the rest.

Found 2026-11-29 by the scheduler consumer: a control plane will take its knowledge store from the
catalog, and the catalog has to be listed by category.

## Acceptance

- `cloud.services.OfferingKind` (blocks/8-services/services.yaml) gains `knowledge`: a knowledge
  store, one store per service instance.
- A new enum `cloud.services.OfferingCategory` with `ai`, `data`, `messaging`, `identity` and
  `operations`. The category follows from the kind by one fixed map written in the block:
  `ai` = model-endpoint, vector, knowledge; `data` = cache, kv, sql, object-store, search;
  `messaging` = queue, stream; `identity` = sso; `operations` = scheduler. The publisher does
  not choose it.
- `Offering` has an Optional field `category` (absent on a row written before this change: not
  yet categorised); `PublishOffering` sets it from the input kind by that map, and no other
  command changes it. The `Offerings` view has a `category` column, and `OfferingPublished`
  carries it.
- `task check:state` stays green: the field is Optional, nothing removed, no invariant added.
- Scenarios: publishing a `knowledge` offering reads category `ai` from the view; one offering of
  each other category reads its category; a test or check fails when a kind has no category.
- No engine, product or repository name of a knowledge store appears in the repository.
