//! `cloudspec render html`: one self-contained page per architecture, in agenticspec's visual
//! language.
//!
//! `map` turns the architecture into the neutral page model; `model`, `page` and `graph` draw
//! that model with the page assets vendored from agenticspec (`assets/agenticspec-render/`,
//! checked against its `LOCK`). When agenticspec publishes its entry point
//! (`agenticspec_render::page::render(&Page)`), the two `pub use` lines below point at it and
//! `model`, `page`, `graph`, the vendored assets and `assets/render-extra.css` go.

mod graph;
pub mod map;
mod model;
mod page;

pub use model::{Badge, Edge, Level, Mark, Node, Page, Panel, Port, Region, Target, FORMAT};
pub use page::render;
