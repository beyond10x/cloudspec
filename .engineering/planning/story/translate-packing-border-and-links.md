---
format: aep.planning-md/3
id: story:translate-packing-border-and-links
kind: story
status: implemented
title: Packing keeps the border and merges links that meet
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T13:23:50Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T13:23:50Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T13:23:50Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: an agenticspec bundle whose packing puts several parts into one unit translates without a refusal its own document did not cause.

## Context

- The runtime consumer's rows R94 and R95 (2026-11-28), on a bundle agenticspec 9bb5998 admits, checked at cloudspec fdcf7e8: one core unit packs a runtime part together with parts the same process holds.
- R94: the document's border names two channel parts (a page and a chat) that the packing puts inside the unit. The translator copies the border as it is, so `generate kubernetes` refuses with `border_without_part` ("<name> is no part").
- R95: the unit packs a loop part with a link to an external part X; the document also has a later link from the unit's runtime part to X. The translator moves the loop's link onto the unit (unit -> X) and then refuses the document's own unit -> X as `link_declared_twice`. Its de-duplication runs only when the later link was itself moved (`crates/cloudspec/src/translate.rs:741`, `.filter(|_| moved)`).
- Until this lands the consumer lists those three parts as external in its packing and says so in its binding.

## Acceptance

- A border entry whose part is packed into a unit resolves to that unit: the translated border names the unit (or the unit's export for that part), each such rewrite is listed in the coverage as mapped with loss, and a border part that resolves to nothing is still refused `border_without_part`.
- Two links that become the same pair after packing are merged whichever of them was moved (the earlier, the later, or both); the merged link keeps the carries of both, and the coverage names the merge.
- Two links declared on the same pair in the source document, neither moved, are still refused `link_declared_twice`.
- A fixture of the R94/R95 shape (one unit packing a runtime, a loop and two border channels, a link from the loop and a link from the runtime to one external part) translates and `generate kubernetes` accepts it; the golden output is committed.
