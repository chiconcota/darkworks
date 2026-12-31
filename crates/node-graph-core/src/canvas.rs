//! Canvas 2D scene model (Phase 4.1–4.4): shapes + text serializable into `project.json`.
//!
//! Lives in the core crate (pure data, no GPU deps) so `DarkNode::Canvas2D` can carry a scene
//! while `filmcraft-canvas` (Vello + cosmic-text) renders it. Coordinates are normalized `0..1`
//! across the canvas; colors are straight RGBA `[0..1]`.

use serde::{Deserialize, Serialize};

/// A full Canvas 2D frame: optional background, vector shapes and text runs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CanvasScene {
    /// Background fill (straight RGBA). `None` = transparent.
    pub background: Option<[f32; 4]>,
    /// Vector shapes drawn in order (later on top).
    pub shapes: Vec<CanvasShape>,
    /// Text runs drawn after shapes (later on top).
    pub texts: Vec<CanvasText>,
}

/// A vector shape with normalized coordinates.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CanvasShape {
    /// Axis-aligned rectangle with optional corner radius.
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        #[serde(default)]
        radius: f32,
        fill: [f32; 4],
    },
    /// Axis-aligned ellipse.
    Ellipse {
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        fill: [f32; 4],
    },
    /// Stroked line segment.
    Line {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        #[serde(default = "one")]
        width: f32,
        stroke: [f32; 4],
    },
    /// Filled polygon (closed automatically).
    Polygon {
        pts: Vec<[f32; 2]>,
        fill: [f32; 4],
    },
}

/// Horizontal alignment of a text run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanvasTextAlign {
    Left,
    Center,
    Right,
}

impl Default for CanvasTextAlign {
    fn default() -> Self {
        Self::Left
    }
}

/// A text run laid out with cosmic-text and filled as vector outlines.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CanvasText {
    pub text: String,
    /// Normalized anchor x.
    pub x: f32,
    /// Normalized anchor y (top of the first line).
    pub y: f32,
    /// Font size in pixels (relative to the sequence height).
    pub size: f32,
    /// Straight RGBA color.
    pub color: [f32; 4],
    /// Font weight (100..900).
    #[serde(default = "weight_default")]
    pub weight: u16,
    #[serde(default)]
    pub align: CanvasTextAlign,
}

fn one() -> f32 {
    1.0
}

fn weight_default() -> u16 {
    400
}
