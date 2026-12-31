//! Xử lý kết xuất vector & dải chuyển sắc cho `ShapeGenerator` Node (Position, Stroke, Feather, Linear/Radial/4-Color Gradient).

use darkworks_node_graph_core::ShapeType;
use filmcraft_project::MaskMode;
use filmcraft_text::raster::{Path, fill};
use rayon::prelude::*;

use crate::effects::{dec, gaussian_boxes};
use crate::gpufx::FxOp;
use crate::graphics::{bounded_raster_size, paint_mask, premul_linear};
use crate::image::Image;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_shape(
    shape_type: ShapeType,
    size: [f32; 2],
    corner_radius: f32,
    color: [f32; 4],
    position: [f32; 2],
    stroke_width: f32,
    stroke_color: [f32; 4],
    feather: f32,
    color_2: [f32; 4],
    color_3: [f32; 4],
    color_4: [f32; 4],
    gradient_angle: f32,
    gradient_midpoint: f32,
    w: usize,
    h: usize,
    scale_xy: (f32, f32),
) -> Image {
    let linear_col = premul_linear(color);
    if matches!(shape_type, ShapeType::SolidMatte) {
        return Image::filled(w, h, linear_col);
    }
    if matches!(
        shape_type,
        ShapeType::LinearGradient | ShapeType::RadialGradient | ShapeType::FourColorGradient
    ) {
        return render_gradient(
            shape_type,
            size,
            color,
            color_2,
            color_3,
            color_4,
            position,
            gradient_angle,
            gradient_midpoint,
            feather,
            w,
            h,
            scale_xy,
        );
    }
    let mut img = Image::new(w, h);
    let sw = (size[0].abs() * scale_xy.0).max(1.0);
    let sh = (size[1].abs() * scale_xy.1).max(1.0);
    let cx = w as f32 * 0.5 + position[0] * scale_xy.0;
    let cy = h as f32 * 0.5 + position[1] * scale_xy.1;
    let (x0, y0, x1, y1) = (cx - sw * 0.5, cy - sh * 0.5, cx + sw * 0.5, cy + sh * 0.5);

    let make_path = |extra: f32| match shape_type {
        ShapeType::Rectangle => Path::rect(x0 - extra, y0 - extra, x1 + extra, y1 + extra),
        ShapeType::RoundedRectangle => Path::round_rect(
            x0 - extra,
            y0 - extra,
            x1 + extra,
            y1 + extra,
            (corner_radius * scale_xy.0.min(scale_xy.1) + extra).max(0.0),
        ),
        ShapeType::Circle => Path::ellipse(
            cx,
            cy,
            (sw * 0.5 + extra).max(0.5),
            (sh * 0.5 + extra).max(0.5),
        ),
        ShapeType::SolidMatte
        | ShapeType::LinearGradient
        | ShapeType::RadialGradient
        | ShapeType::FourColorGradient => Path::rect(0.0, 0.0, w as f32, h as f32),
    };

    let stroke_px = (stroke_width * scale_xy.0.min(scale_xy.1)).max(0.0);
    if stroke_px > 0.25 && stroke_color[3] > 0.001 {
        let outer = make_path(stroke_px);
        paint_path(&mut img, &outer, premul_linear(stroke_color), w, h);
    }

    let inner = make_path(0.0);
    paint_path(&mut img, &inner, linear_col, w, h);

    let f_px = (feather * scale_xy.0.min(scale_xy.1)).max(0.0);
    if f_px > 0.3 {
        let (rx, ry) = gaussian_boxes(w, h, f_px, f_px);
        FxOp::Gaussian { rx, ry, repeat: false }.apply(&mut img);
    }
    img
}

#[allow(clippy::too_many_arguments)]
fn render_gradient(
    shape_type: ShapeType,
    size: [f32; 2],
    c1: [f32; 4],
    c2: [f32; 4],
    c3: [f32; 4],
    c4: [f32; 4],
    position: [f32; 2],
    angle_deg: f32,
    midpoint: f32,
    feather: f32,
    w: usize,
    h: usize,
    scale_xy: (f32, f32),
) -> Image {
    let mut img = Image::new(w, h);
    if w == 0 || h == 0 {
        return img;
    }
    let wf = w as f32;
    let hf = h as f32;
    let cx = wf * 0.5 + position[0] * scale_xy.0;
    let cy = hf * 0.5 + position[1] * scale_xy.1;
    let sw = if size[0] > 1.0 { size[0] * scale_xy.0 } else { wf };
    let sh = if size[1] > 1.0 { size[1] * scale_xy.1 } else { hf };
    let rad = angle_deg.to_radians();
    let (dx, dy) = (rad.cos(), rad.sin());
    let span = ((dx * sw).abs() + (dy * sh).abs()).max(1.0);
    let mid = midpoint.clamp(0.05, 0.95);
    let gamma = 0.5f32.ln() / mid.ln();
    let rad_max = (sw * 0.5).hypot(sh * 0.5).max(1.0);
    let pts = [
        (cx - sw * 0.25, cy - sh * 0.25),
        (cx + sw * 0.25, cy - sh * 0.25),
        (cx - sw * 0.25, cy + sh * 0.25),
        (cx + sw * 0.25, cy + sh * 0.25),
    ];
    let cs = [c1, c2, c3, c4];
    let blend_exp = 1.5f32;

    img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        let py = y as f32 + 0.5;
        for x in 0..w {
            let px = x as f32 + 0.5;
            let (srgb, a) = if matches!(shape_type, ShapeType::FourColorGradient) {
                let mut acc = [0.0f32; 4];
                let mut wsum = 0.0f32;
                for (i, p) in pts.iter().enumerate() {
                    let d = (px - p.0).hypot(py - p.1).max(1.0);
                    let wgt = 1.0 / d.powf(blend_exp);
                    for k in 0..4 {
                        acc[k] += cs[i][k] * wgt;
                    }
                    wsum += wgt;
                }
                ([acc[0] / wsum, acc[1] / wsum, acc[2] / wsum], (acc[3] / wsum).clamp(0.0, 1.0))
            } else {
                let t = match shape_type {
                    ShapeType::RadialGradient => ((px - cx).hypot(py - cy) / rad_max).clamp(0.0, 1.0),
                    _ => (((px - cx) * dx + (py - cy) * dy) / span + 0.5).clamp(0.0, 1.0),
                };
                let t = t.powf(gamma);
                let mix = |u: f32, v: f32| u + (v - u) * t;
                ([mix(c1[0], c2[0]), mix(c1[1], c2[1]), mix(c1[2], c2[2])], mix(c1[3], c2[3]).clamp(0.0, 1.0))
            };
            let lin = dec(srgb);
            row[x * 4..x * 4 + 4].copy_from_slice(&[lin[0] * a, lin[1] * a, lin[2] * a, a]);
        }
    });

    let f_px = (feather * scale_xy.0.min(scale_xy.1)).max(0.0);
    if f_px > 0.3 {
        let (rx, ry) = gaussian_boxes(w, h, f_px, f_px);
        FxOp::Gaussian { rx, ry, repeat: false }.apply(&mut img);
    }
    img
}

fn paint_path(img: &mut Image, path: &Path, color: [f32; 4], w: usize, h: usize) {
    if let Some(bb) = path.bounds() {
        let bx0 = (bb.0.floor() as i32).max(0);
        let by0 = (bb.1.floor() as i32).max(0);
        let bx1 = (bb.2.ceil() as i32).min(w as i32);
        let by1 = (bb.3.ceil() as i32).min(h as f32 as i32);
        let mw = (bx1 - bx0).max(0) as f32;
        let mh = (by1 - by0).max(0) as f32;
        if let Some((rw, rh)) = bounded_raster_size(mw, mh) {
            let mask = fill(path, rw, rh, -bx0 as f32, -by0 as f32);
            paint_mask(img, &mask, bx0, by0, color, 1.0);
        }
    }
}

/// Kết xuất `PenMask` thành một matte alpha (Task 4.7): đa giác tự do trong hệ toạ độ chuẩn hoá
/// [0,1], fill đen trắng (premultiplied) với feather và tuỳ chọn invert. Không input texture —
/// đây là node generator matte, nối vào `Matte Out` / `Garbage Matte` của Keyer hay Mask của Blend.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_pen_mask(
    points: &[[f32; 2]],
    feather: f32,
    opacity: f32,
    invert: bool,
    closed: bool,
    w: usize,
    h: usize,
) -> Image {
    let mut img = Image::filled(w, h, [0.0, 0.0, 0.0, 0.0]);
    if points.len() < 3 || w == 0 || h == 0 {
        return img;
    }
    // Chuyển điểm chuẩn hoá → pixel. Đóng đa giác nếu cần.
    let mut pts: Vec<[f32; 2]> = points
        .iter()
        .map(|p| [p[0].clamp(0.0, 1.0) * w as f32, p[1].clamp(0.0, 1.0) * h as f32])
        .collect();
    if closed && pts.len() >= 3 && pts.first() != pts.last() {
        pts.push(pts[0]);
    }
    let flat = crate::mask::FlatMask {
        pts: pts.clone(),
        mode: MaskMode::None,
        feather: feather.max(0.0),
        expansion: 0.0,
        opacity: opacity.clamp(0.0, 1.0),
        inverted: invert,
    };
    // `coverage` lọc mode != None; dùng trực tiếp một mask tạm thời đặt mode Add.
    let cov = crate::mask::coverage(
        &[crate::mask::FlatMask {
            pts: flat.pts,
            mode: MaskMode::Add,
            feather: flat.feather,
            expansion: 0.0,
            opacity: flat.opacity,
            inverted: flat.inverted,
        }],
        w,
        h,
    );
    if let Some(cov) = cov {
        img.px.par_chunks_mut(4).zip(cov.par_iter()).for_each(|(p, &c)| {
            p[0] = 0.0;
            p[1] = 0.0;
            p[2] = 0.0;
            p[3] = c;
        });
    }
    img
}
