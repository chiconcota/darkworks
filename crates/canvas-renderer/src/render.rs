//! Render a [`CanvasScene`] with Vello (CPU rasterizer) + cosmic-text.
//!
//! Output is premultiplied linear-light RGBA f32 in row-major order — the exact
//! layout the compositor's `Image` uses — so a Generator Node can feed it straight
//! into the node graph without a conversion pass.

use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight};
use swash::scale::ScaleContext;
use swash::zeno::PathData;
use vello_cpu::color::{AlphaColor, Srgb};
use darkworks_node_graph_core::canvas::{CanvasScene, CanvasShape, CanvasText, CanvasTextAlign};
use vello_cpu::kurbo::{BezPath, Point, Rect, Shape};
use vello_cpu::{Pixmap, RenderContext, Resources};

/// Render a scene at `w` x `h` pixels. Returns premultiplied linear-light RGBA f32
/// (4 floats per pixel, row-major). Never panics: invalid dimensions clamp to 1 px
/// and empty scenes produce a transparent frame.
pub fn render_scene(scene: &CanvasScene, w: u32, h: u32) -> Vec<f32> {
    let w = w.clamp(1, u16::MAX as u32) as u16;
    let h = h.clamp(1, u16::MAX as u32) as u16;
    let (wf, hf) = (f32::from(w), f32::from(h));

    let mut ctx = RenderContext::new(w, h);
    let mut resources = Resources::new();

    if let Some(bg) = scene.background {
        ctx.set_paint(paint_type(bg));
        ctx.fill_rect(&Rect::new(0.0, 0.0, f64::from(wf), f64::from(hf)));
    }

    for shape in &scene.shapes {
        draw_shape(&mut ctx, shape, wf, hf);
    }

    draw_texts(&mut ctx, &scene.texts, wf, hf);

    ctx.flush();
    let mut target = Pixmap::new(w, h);
    ctx.render(&mut target, &mut resources);

    // Vello emits premultiplied sRGB8; linearize in place to premultiplied linear
    // (scaling each channel by the same factor keeps premultiplication valid).
    let mut out = Vec::with_capacity(target.data().len() * 4);
    for px in target.data() {
        out.push(srgb_to_linear(px.r));
        out.push(srgb_to_linear(px.g));
        out.push(srgb_to_linear(px.b));
        out.push(f32::from(px.a) / 255.0);
    }
    out
}

fn paint_type(c: [f32; 4]) -> AlphaColor<Srgb> {
    AlphaColor::<Srgb>::new([c[0], c[1], c[2], c[3]])
}

fn draw_shape(ctx: &mut RenderContext, shape: &CanvasShape, wf: f32, hf: f32) {
    match shape {
        CanvasShape::Rect { x, y, w, h, radius, fill } => {
            ctx.set_paint(paint_type(*fill));
            let rect = Rect::new(
                f64::from(x * wf),
                f64::from(y * hf),
                f64::from((x + w) * wf),
                f64::from((y + h) * hf),
            );
            if *radius <= 0.001 {
                ctx.fill_rect(&rect);
            } else {
                let rr = vello_cpu::kurbo::RoundedRect::from_rect(
                    rect,
                    vello_cpu::kurbo::RoundedRectRadii::from_single_radius(f64::from(*radius)),
                );
                let mut path = BezPath::new();
                for el in rr.path_elements(0.1) {
                    path.push(el);
                }
                ctx.fill_path(&path);
            }
        }
        CanvasShape::Ellipse { cx, cy, rx, ry, fill } => {
            ctx.set_paint(paint_type(*fill));
            let rect = Rect::new(
                f64::from((cx - rx) * wf),
                f64::from((cy - ry) * hf),
                f64::from((cx + rx) * wf),
                f64::from((cy + ry) * hf),
            );
            let ell = vello_cpu::kurbo::Ellipse::from_rect(rect);
            let mut path = BezPath::new();
            for el in ell.path_elements(0.1) {
                path.push(el);
            }
            ctx.fill_path(&path);
        }
        CanvasShape::Line { x0, y0, x1, y1, width, stroke } => {
            ctx.set_paint(paint_type(*stroke));
            let mut path = BezPath::new();
            path.move_to(Point::new((x0 * wf) as f64, (y0 * hf) as f64));
            path.line_to(Point::new((x1 * wf) as f64, (y1 * hf) as f64));
            ctx.set_stroke(vello_cpu::kurbo::Stroke::new(*width as f64));
            ctx.stroke_path(&path);
        }
        CanvasShape::Polygon { pts, fill } => {
            ctx.set_paint(paint_type(*fill));
            let mut path = BezPath::new();
            let mut first = true;
            for p in pts {
                let pt = Point::new((p[0] * wf) as f64, (p[1] * hf) as f64);
                if first {
                    path.move_to(pt);
                    first = false;
                } else {
                    path.line_to(pt);
                }
            }
            if !pts.is_empty() {
                path.close_path();
            }
            ctx.fill_path(&path);
        }
    }
}

fn draw_texts(ctx: &mut RenderContext, texts: &[CanvasText], wf: f32, hf: f32) {
    if texts.is_empty() {
        return;
    }
    let mut font_system = FontSystem::new();
    let mut scale_ctx = ScaleContext::new();

    for t in texts {
        draw_text(ctx, t, wf, hf, &mut font_system, &mut scale_ctx);
    }
}

fn draw_text(
    ctx: &mut RenderContext,
    t: &CanvasText,
    wf: f32,
    hf: f32,
    font_system: &mut FontSystem,
    scale_ctx: &mut ScaleContext,
) {
    let size = t.size.max(1.0);
    let line_h = size * 1.2;
    let mut buffer = Buffer::new(font_system, Metrics::new(size, line_h));
    let weight = Weight(t.weight.max(100));
    let attrs = Attrs::new().family(Family::SansSerif).weight(weight);
    buffer.set_text(&t.text, &attrs, Shaping::Advanced, None);
    buffer.shape_until_scroll(font_system, true);

    let anchor_x = t.x * wf;
    let anchor_y = t.y * hf;

    for run in buffer.layout_runs() {
        let run_w = run.line_w;
        let x_off = match t.align {
            CanvasTextAlign::Left => 0.0,
            CanvasTextAlign::Center => -run_w * 0.5,
            CanvasTextAlign::Right => -run_w,
        };
        for glyph in run.glyphs.iter() {
            let pg = glyph.physical((0.0, 0.0), 1.0);
            let gx = pg.x;
            let gy = pg.y;
            let Some(font) = font_system.get_font(glyph.font_id, weight) else {
                continue;
            };
            let mut scaler = scale_ctx
                .builder(font.as_swash())
                .size(glyph.font_size)
                .build();
            let Some(outline) = scaler.scale_outline(glyph.glyph_id) else {
                continue;
            };
            ctx.set_paint(paint_type(t.color));
            let mut path = BezPath::new();
            let (base_x, base_y) = (anchor_x + x_off + gx as f32, anchor_y + gy as f32);
            for cmd in outline.path().commands() {
                match cmd {
                    swash::zeno::Command::MoveTo(p) => path.move_to(pt(p, base_x, base_y)),
                    swash::zeno::Command::LineTo(p) => path.line_to(pt(p, base_x, base_y)),
                    swash::zeno::Command::QuadTo(c, p) => {
                        path.quad_to(pt(c, base_x, base_y), pt(p, base_x, base_y))
                    }
                    swash::zeno::Command::CurveTo(c1, c2, p) => path.curve_to(
                        pt(c1, base_x, base_y),
                        pt(c2, base_x, base_y),
                        pt(p, base_x, base_y),
                    ),
                    swash::zeno::Command::Close => path.close_path(),
                }
            }
            ctx.fill_path(&path);
        }
    }
}

fn pt(p: swash::zeno::Point, base_x: f32, base_y: f32) -> Point {
    Point::new((p.x as f64) + f64::from(base_x), (p.y as f64) + f64::from(base_y))
}

#[inline]
fn srgb_to_linear(u8: u8) -> f32 {
    let c = f32::from(u8) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
