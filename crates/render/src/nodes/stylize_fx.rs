//! Xử lý hiệu ứng Tầng B1 Cụm 2: `ChannelBlur` và 13 chế độ `DistortLens` mở rộng (GPU `NodeFxOp` + CPU FilmCraft parity).

use darkworks_node_graph_core::{
    BlurDimensions, DarkNode, DistortType, EvaluationContext, NodeGraphDoc,
};
use filmcraft_color::WorkingSpace;
use filmcraft_geom::Vec2;
use filmcraft_project::{Param, ParamValue, find_effect};
use filmcraft_time::Tick;

use crate::effects::{FxCtx, dec, gaussian_boxes};
use crate::gpufx::FxOp;
use crate::image::Image;
use crate::nodes::NodeFxOp;
use crate::nodes::signals::{modulated_scalar, modulated_vec2};

fn set_fx_param(inst: &mut filmcraft_project::EffectInstance, id: &str, val: ParamValue) {
    if let Some(p) = inst.param_mut(id) {
        p.value = val;
    } else {
        inst.params.insert(id.to_string(), Param::new(val));
    }
}

fn default_fx_ctx(px_scale: f32, time_sec: f64) -> FxCtx<'static> {
    FxCtx {
        t: Tick::from_seconds_f64(time_sec.max(0.0)),
        px_scale,
        mask_scale: px_scale,
        seconds: time_sec.max(0.0),
        timecode: "",
        clip_name: "",
        project: None,
        env: None,
        frame_rate: 30.0,
        working: WorkingSpace::default(),
    }
}

fn resolved_channel_radii(
    channel_radii: [f32; 4],
    base_radius: f32,
    px_scale: f32,
) -> [f32; 4] {
    let custom = channel_radii.iter().any(|&v| v > 1e-3);
    if custom {
        channel_radii.map(|v| (v * px_scale).max(0.0))
    } else {
        let r = (base_radius * px_scale).max(0.0);
        [r, r * 0.5, 0.0, 0.0]
    }
}

/// Biên dịch `BlurType::ChannelBlur` sang chuỗi `NodeFxOp::ChannelBlurBox` trên GPU.
pub(crate) fn push_channel_blur_gpu_ops(
    channel_radii: [f32; 4],
    base_radius: f32,
    dimensions: BlurDimensions,
    repeat_edge: bool,
    size: [usize; 2],
    px_scale: f32,
    ops: &mut Vec<FxOp>,
) {
    let radii = resolved_channel_radii(channel_radii, base_radius, px_scale);
    let [w, h] = size;
    for (ch, r) in radii.into_iter().enumerate() {
        if r < 0.1 {
            continue;
        }
        let (rx_on, ry_on) = match dimensions {
            BlurDimensions::Both => (r, r),
            BlurDimensions::Horizontal => (r, 0.0),
            BlurDimensions::Vertical => (0.0, r),
        };
        let (rx, ry) = gaussian_boxes(w, h, rx_on, ry_on);
        for rad in rx {
            ops.push(FxOp::Node(NodeFxOp::ChannelBlurBox {
                ch: ch as u8,
                r: rad.min(256),
                vertical: false,
                repeat: repeat_edge,
            }));
        }
        for rad in ry {
            ops.push(FxOp::Node(NodeFxOp::ChannelBlurBox {
                ch: ch as u8,
                r: rad.min(256),
                vertical: true,
                repeat: repeat_edge,
            }));
        }
    }
}

pub(crate) fn apply_channel_blur(
    img: &mut Image,
    channel_radii: [f32; 4],
    base_radius: f32,
    dimensions: BlurDimensions,
    repeat_edge: bool,
    px_scale: f32,
) {
    let mut ops = Vec::new();
    push_channel_blur_gpu_ops(
        channel_radii,
        base_radius,
        dimensions,
        repeat_edge,
        [img.w, img.h],
        px_scale,
        &mut ops,
    );
    for op in ops {
        op.apply(img);
    }
}

/// Tham số đầy đủ cho 13 chế độ mở rộng của `DistortLens` (Tầng B1 Cụm 2).
pub(crate) struct StylizeDistortParams {
    pub distort_type: DistortType,
    pub intensity: f32,
    pub radius: f32,
    pub center: [f32; 2],
    pub feather: f32,
    pub color: [f32; 4],
    pub angle_deg: f32,
    pub secondary: bool,
    pub time_sec: f64,
    pub px_scale: f32,
}

fn build_gpu_node_op(p: &StylizeDistortParams, lw: usize, lh: usize) -> Option<NodeFxOp> {
    let cx = lw as f32 * (0.5 + p.center[0] * 0.5);
    let cy = lh as f32 * (0.5 + p.center[1] * 0.5);
    let min_dim = lw.min(lh) as f32;
    let max_dim = lw.max(lh) as f32;
    match p.distort_type {
        DistortType::Spherize => Some(NodeFxOp::Spherize {
            r: (p.radius.max(0.05) * 0.5 * min_dim * p.intensity.abs().max(0.1)).max(0.0),
            cx,
            cy,
        }),
        DistortType::Magnify => Some(NodeFxOp::Magnify {
            cx,
            cy,
            mag: (1.0 + p.intensity * 1.5).max(0.1),
            size: (p.radius.max(0.05) * 0.45 * min_dim).max(1.0),
            feather: (p.feather.clamp(0.0, 1.0) * 60.0 * p.px_scale).max(0.0),
            opacity: 1.0,
            square: p.secondary,
        }),
        DistortType::Emboss | DistortType::ColorEmboss => {
            let dir = (p.angle_deg as f64).to_radians();
            let relief = (p.radius.max(0.1) * 4.0 * p.px_scale).max(0.25);
            Some(NodeFxOp::Emboss {
                dx: (dir.cos() as f32) * relief,
                dy: (-dir.sin() as f32) * relief,
                contrast: p.intensity.abs().clamp(0.0, 4.0),
                blend: p.feather.clamp(0.0, 1.0),
                keep_color: matches!(p.distort_type, DistortType::ColorEmboss),
            })
        }
        DistortType::BevelAlpha => {
            let ang = (p.angle_deg as f64).to_radians();
            Some(NodeFxOp::BevelAlpha {
                th: (p.radius.max(0.1) * 4.0 * p.px_scale).max(0.5),
                lx: ang.cos() as f32,
                ly: -(ang.sin() as f32),
                intensity: p.intensity.clamp(0.0, 4.0),
            })
        }
        DistortType::LensFlare => Some(NodeFxOp::LensFlare {
            cx,
            cy,
            br: p.intensity.max(0.0),
            blend: p.feather.clamp(0.0, 1.0) * 0.5,
            size: (p.radius.max(0.1) * max_dim).max(8.0),
            color: dec([p.color[0], p.color[1], p.color[2]]),
            lens: if p.secondary { 3 } else { 0 },
            ghosts: 3,
        }),
        _ => None,
    }
}

/// Biên dịch nhóm mở rộng `DistortLens` sang GPU (`Some(())`) hoặc trả `None` cho nhóm multi-pass CPU.
pub(crate) fn push_distort_tier_b_gpu_ops(
    doc: &NodeGraphDoc,
    sig_ctx: &EvaluationContext,
    id: usize,
    node: &DarkNode,
    size: [usize; 2],
    scale_time: (f32, f64),
    ops: &mut Vec<FxOp>,
) -> Option<()> {
    let DarkNode::DistortLens {
        distort_type,
        intensity,
        radius,
        center,
        feather,
        color,
        angle_deg,
        secondary,
    } = node
    else {
        return Some(());
    };
    let eff_int = modulated_scalar(doc, sig_ctx, id, 1, *intensity);
    let eff_center = modulated_vec2(doc, sig_ctx, id, 2, *center);
    let p = StylizeDistortParams {
        distort_type: *distort_type,
        intensity: eff_int,
        radius: *radius,
        center: eff_center,
        feather: *feather,
        color: *color,
        angle_deg: *angle_deg,
        secondary: *secondary,
        time_sec: scale_time.1,
        px_scale: scale_time.0,
    };
    let op = build_gpu_node_op(&p, size[0], size[1])?;
    ops.push(FxOp::Node(op));
    Some(())
}

/// Thực thi CPU cho 13 chế độ mở rộng của `DistortLens` (GPU-parity hoặc FilmCraft VFX oracle).
pub(crate) fn apply_distort_tier_b(img: &mut Image, p: &StylizeDistortParams) {
    if let Some(op) = build_gpu_node_op(p, img.w, img.h) {
        op.apply(img);
        return;
    }
    let id = match p.distort_type {
        DistortType::DropShadow => "drop_shadow",
        DistortType::LongShadow => "long_shadow",
        DistortType::AlphaStroke => "stroke",
        DistortType::Glint => "glint",
        DistortType::VolumetricRays => "volumetric_rays",
        DistortType::RoughenEdges => "roughen_edges",
        DistortType::BrushStrokes => "brush_strokes",
        _ => return,
    };
    let Some(def) = find_effect(id) else {
        return;
    };
    let mut inst = def.instance();
    let inv_scale = f64::from(p.px_scale.max(1e-4));
    // `effects::point` (`pv`) nhân thêm `cx.px_scale`, nên truyền tọa độ chưa nhân scale để khớp ở mọi mức preview (1/1, 1/2, 1/4).
    let cx_px = img.w as f64 * (0.5 + p.center[0] as f64 * 0.5) / inv_scale;
    let cy_px = img.h as f64 * (0.5 + p.center[1] as f64 * 0.5) / inv_scale;
    match p.distort_type {
        DistortType::DropShadow => {
            set_fx_param(&mut inst, "color", ParamValue::Color(p.color));
            set_fx_param(&mut inst, "opacity", ParamValue::Float((p.intensity.clamp(0.0, 1.0) * 100.0) as f64));
            set_fx_param(&mut inst, "direction", ParamValue::Float(p.angle_deg as f64));
            set_fx_param(&mut inst, "distance", ParamValue::Float((p.radius.max(0.0) * 40.0) as f64));
            set_fx_param(&mut inst, "softness", ParamValue::Float((p.feather.clamp(0.0, 1.0) * 40.0) as f64));
            set_fx_param(&mut inst, "only", ParamValue::Bool(p.secondary));
        }
        DistortType::LongShadow => {
            set_fx_param(&mut inst, "color", ParamValue::Color(p.color));
            set_fx_param(&mut inst, "opacity", ParamValue::Float((p.intensity.clamp(0.0, 1.0) * 100.0) as f64));
            set_fx_param(&mut inst, "angle", ParamValue::Float(p.angle_deg as f64));
            set_fx_param(&mut inst, "length", ParamValue::Float((p.radius.max(0.0) * 200.0) as f64));
            set_fx_param(&mut inst, "fade", ParamValue::Bool(!p.secondary));
            set_fx_param(&mut inst, "only", ParamValue::Bool(false));
        }
        DistortType::AlphaStroke => {
            set_fx_param(&mut inst, "color", ParamValue::Color(p.color));
            set_fx_param(&mut inst, "opacity", ParamValue::Float((p.intensity.clamp(0.0, 1.0) * 100.0) as f64));
            set_fx_param(&mut inst, "width", ParamValue::Float((p.radius.max(0.0) * 20.0) as f64));
            set_fx_param(&mut inst, "position", ParamValue::Choice(if p.secondary { 2 } else { 0 }));
        }
        DistortType::Glint => {
            set_fx_param(&mut inst, "color", ParamValue::Color(p.color));
            set_fx_param(&mut inst, "intensity", ParamValue::Float((p.intensity.max(0.0) * 100.0) as f64));
            set_fx_param(&mut inst, "length", ParamValue::Float((p.radius.max(0.0) * 160.0) as f64));
            set_fx_param(&mut inst, "threshold", ParamValue::Float(((1.0 - p.feather.clamp(0.0, 0.95)) * 100.0) as f64));
            set_fx_param(&mut inst, "rotation", ParamValue::Float(p.angle_deg as f64));
            set_fx_param(&mut inst, "rays", ParamValue::Choice(if p.secondary { 2 } else { 1 }));
        }
        DistortType::VolumetricRays => {
            set_fx_param(&mut inst, "color", ParamValue::Color(p.color));
            set_fx_param(&mut inst, "center", ParamValue::Vec2(Vec2::new(cx_px, cy_px)));
            set_fx_param(&mut inst, "intensity", ParamValue::Float((p.intensity.max(0.0) * 100.0) as f64));
            set_fx_param(&mut inst, "length", ParamValue::Float((p.radius.clamp(0.0, 2.0) * 80.0) as f64));
            set_fx_param(&mut inst, "threshold", ParamValue::Float(((1.0 - p.feather.clamp(0.0, 0.95)) * 100.0) as f64));
            set_fx_param(&mut inst, "only", ParamValue::Bool(p.secondary));
        }
        DistortType::RoughenEdges => {
            // Kích hoạt `Roughen Color` (1) khi không bật Alpha Cut Only và alpha màu > 0.
            let colored = !p.secondary && p.color[3] > 0.01;
            set_fx_param(&mut inst, "edge_type", ParamValue::Choice(u32::from(colored)));
            set_fx_param(&mut inst, "edge_color", ParamValue::Color(p.color));
            set_fx_param(&mut inst, "border", ParamValue::Float((p.intensity.max(0.0) * 24.0) as f64));
            set_fx_param(&mut inst, "scale", ParamValue::Float((p.radius.max(0.1) * 120.0) as f64));
            set_fx_param(&mut inst, "sharpness", ParamValue::Float((p.feather.clamp(0.0, 1.0) * 4.0) as f64));
            set_fx_param(&mut inst, "evolution", ParamValue::Float(p.time_sec * 90.0));
        }
        DistortType::BrushStrokes => {
            set_fx_param(&mut inst, "angle", ParamValue::Float(p.angle_deg as f64));
            set_fx_param(&mut inst, "length", ParamValue::Float((p.intensity.max(0.1) * 16.0) as f64));
            set_fx_param(&mut inst, "density", ParamValue::Float((p.radius.max(0.1) * 100.0) as f64));
        }
        _ => {}
    }
    let cx = default_fx_ctx(p.px_scale, p.time_sec);
    crate::effects::apply(img, &inst, &cx);
}
