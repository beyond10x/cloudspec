//! `cloudspec render html`: one self-contained page per architecture, drawn by agenticspec's
//! renderer (`agenticspec_render::page::render`, crate `agenticspec-render`, pinned by `rev` in
//! `Cargo.toml`).
//!
//! `map` turns the architecture into that crate's render model (`agenticspec-render-model/1`,
//! `agenticspec_render::page::Page`); the crate draws the page from the model alone.

pub mod embed;
pub mod layers;
pub mod map;
pub mod tiers;

pub use agenticspec_render::page::render;
