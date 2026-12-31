//! Canvas 2D Generator Node for Darkworks (Phase 4.1–4.4).
//!
//! Renders vector shapes, infographics and karaoke subtitle text with Vello (CPU
//! rasterizer) + cosmic-text, producing a premultiplied linear-light RGBA f32 frame
//! that a Generator Node feeds into the node graph (GPU texture downstream).

pub mod render;
#[cfg(test)]
mod tests;

pub use render::render_scene;
