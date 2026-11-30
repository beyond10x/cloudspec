# Rendering by layer

An architecture that declares `tiers` is drawn in tiers instead: one band per tier in the
declared order, then "no tier" (§ Tiers); everything else on this page holds for it too.

`cloudspec render html` draws the stack: the top-level regions of the page model are bands, one
per layer present, in layer order (1 contracts, 2 infrastructure for a node pool, 3 scope,
4 resources, 5 workloads, 6 platform, 7 edge, 8 service instances, 10 binding with `--binding`,
13 actors), and a last band "outside the layers" for an external part that keeps a kind of its
source that is no kind of the format. The page model sets `layout: bands`, so agenticspec's renderer (`agenticspec-render` at
d34ea91) draws each band across the page and stacks the bands top to bottom in that order; what
a band holds is laid out inside it, and an edge between two bands runs through the gaps between
them, on lanes the edges between bands share. A node sits in the
band of its block's layer: layer 1 for a contract of a pack (`contracts/<pack>/`), else from one
table of block and `blocks/` directory (`crates/cloudspec/src/render/layers.rs`); the badge
`layer` names it in the model. Scope and group regions nest inside the workload band (inside a
scope band when no workload is drawn; § Groups); a part of another layer in a scope names that
scope in a badge. Links cross bands. The panel "Coverage by layer" totals the coverage entries per
layer of the part they produced, by status (`mapped`, `mapped_with_loss`, `refused`, then
`not_expressed`), with a last row for the entries that produced none. A link with an end that
is no node (a scope, a group, or a name
of no part) is no edge: the renderer refuses such an end (`edge_end_unknown`), so the link is listed in the panel "Links not
drawn" and no page is refused. Every edge end the page hands to the renderer is a node or a
declared port of one (`node.port`); `cloudspec render html` runs the renderer's check
(`Page::check`) on the page before it writes the model or the page. That check also refuses a
port whose node is no node (`port_node_unknown`), a node whose region is no region and no node
(`node_region_unknown`) and a mark whose target is no node, no port declared on its node and no
region (`mark_target_unknown`).

A mark of a check result (`--check`, a violation or a warning) goes on what its `subject` names,
by one rule (`crates/cloudspec/src/render/map.rs`, `mark_target`):

1. The subject names a part, or a link `from->to:carries` names two, `from` first.
2. A violation that names a `port` goes on that port of the first named node that declares it.
3. Otherwise it goes on the first named part that the page draws: a node's card, or the region
   of a scope or a group (its frame label, or its card while collapsed). A port the node does not
   declare is dropped from the target and stays in the panel "Refusals".
4. A subject that names nothing the page draws (the architecture, a journey, a contract, a border
   name or a link end of no part) goes on the page's first node: the first part in document order
   that is a node, or the binding's node when no part is one. A page with no node puts it on its
   first band; a page with no node and no region draws no mark, only the row of the panel.

The panels "Refusals" and "Warnings" name the subject as written (a link by its `from`), so the
row says what the check refused when its mark sits elsewhere. A test renders every architecture
under `fixtures/render/` and every one under `architectures/` that the check accepts, each without
and with its check result and coverage, and holds every reference of each page to these rules
(`render::references`).

A band's frame reads its layer's name and `in layer <n>` (the last band `other blocks`, `in no
layer`); a top-level scope reads `in` its band's name. Each region names what holds it, because
the renderer heads a region that names neither `in` nor `per` with its own label a second time.
A region's `in` is the text of that heading only: the renderer finds the band of a node by the
region tree (the node's `region` and the regions nested in each band), not by `in`.

A row of cards is at most 2400 px wide (the renderer's `page::WRAP_WIDTH`). The cards of a band's
row, and the cards a region's frame holds (a scope, an open group), that side by side would be
wider go into as many rows as keep each within it, shared out evenly, in the order the one row
had them; a row that fits is drawn in one. So a band of many nodes opens at a readable zoom: a
band of 24 workloads is three rows of eight, the page 1696 × 482 px, which opens at 0.71 in the
renderer's reference view of 1200 × 638 px; at 277e0e5 the 24 cards were one row (test
`render::a_band_of_many_workloads_wraps_into_rows_and_opens_readable`, which asserts at least
two rows, each within the wrap width, and a zoom of at least 0.45). The model carries no row:
wrapping is the renderer's layout of the page.

A card shows what tells the parts of a group apart: `kind`, `replicas`, served ports, `provides`,
the contracts of a workload's `needs`, the contract of a need, `external`, `border`. A card badge
whose value is the same on every card of a group of two or more nodes is not drawn on those cards;
the panel "Same on every card of a group" names it once with the number of cards. Every other
property is a row of the renderer's table "Details", under the graph, with its value on each node.
The renderer's legend lists group names only, and a group's name is also each card's subtitle, so
a value named in the legend would be drawn on every card again; a legend line per group is for
agenticspec to add.

The panel "Links" lists every link as written: from, to, protocol, carries, and whether its edge
is drawn. The panel "Coverage" lists every entry of the coverage report: the part it produced,
step, object, status, to, rule, reason and gap (of a `not_expressed` entry, the gap when it has
one) and note. The panels that list one row per item ("Links", "Links not drawn", "Ports", "Refusals",
"Coverage") are `place: below`: across the page under the graph. The summaries ("Same on every
card of a group", "Coverage by layer") stay in the column beside the graph. The renderer wraps a
cell value longer than 32 characters and gives it its full value as its title.
