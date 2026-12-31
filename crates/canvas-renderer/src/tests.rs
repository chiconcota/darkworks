//! Smoke tests: shapes and text actually paint pixels, and transparent areas stay 0.

use darkworks_node_graph_core::canvas::{CanvasScene, CanvasShape, CanvasText, CanvasTextAlign};
use crate::render_scene;

#[test]
fn solid_rect_paints_and_background_stays() {
    let scene = CanvasScene {
        background: Some([0.0, 0.0, 0.0, 1.0]),
        shapes: vec![CanvasShape::Rect {
            x: 0.25,
            y: 0.25,
            w: 0.5,
            h: 0.5,
            radius: 0.0,
            fill: [1.0, 0.0, 0.0, 1.0],
        }],
        texts: vec![],
    };
    let px = render_scene(&scene, 64, 64);
    assert_eq!(px.len(), 64 * 64 * 4);
    // Centre of the red square: r > 0.5, b < 0.1 (linearised sRGB red ~ 1.0).
    let c = px[(32 * 64 + 32) * 4..][..4].to_vec();
    assert!(c[0] > 0.5, "centre r = {}", c[0]);
    assert!(c[2] < 0.1, "centre b = {}", c[2]);
    // Top-left corner is the black background.
    let corner = px[0..4].to_vec();
    assert!(corner[3] > 0.95, "corner alpha = {}", corner[3]);
}

#[test]
fn ellipse_paints_only_inside() {
    let scene = CanvasScene {
        background: None,
        shapes: vec![CanvasShape::Ellipse {
            cx: 0.5,
            cy: 0.5,
            rx: 0.25,
            ry: 0.25,
            fill: [0.0, 1.0, 0.0, 1.0],
        }],
        texts: vec![],
    };
    let px = render_scene(&scene, 64, 64);
    // Centre inside ellipse: green painted.
    assert!(px[(32 * 64 + 32) * 4 + 1] > 0.5);
    // Far corner outside ellipse: transparent.
    assert!(px[(2 * 64 + 2) * 4 + 3] < 0.05);
}

#[test]
fn text_paints_glyphs() {
    let scene = CanvasScene {
        background: Some([0.0, 0.0, 0.0, 1.0]),
        shapes: vec![],
        texts: vec![CanvasText {
            text: "DARKWORKS".into(),
            x: 0.05,
            y: 0.05,
            size: 24.0,
            color: [1.0, 1.0, 0.0, 1.0],
            weight: 700,
            align: CanvasTextAlign::Left,
        }],
    };
    let px = render_scene(&scene, 256, 128);
    // Some pixel should be yellow-ish (r>0.3 and g>0.3), proving glyphs rasterised.
    let mut painted = 0usize;
    for i in (0..px.len()).step_by(4) {
        if px[i] > 0.3 && px[i + 1] > 0.3 && px[i + 3] > 0.5 {
            painted += 1;
        }
    }
    assert!(painted > 40, "only {painted} yellow pixels painted");
}
