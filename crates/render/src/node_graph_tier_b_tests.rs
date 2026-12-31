use super::*;
use crate::gpufx::FxOp;
use crate::nodes::transform_blend::TransitionRenderParams;
use darkworks_node_graph_core::{
    BlurDimensions, BlurType, ColorGradeExtra, DistortType, KeyerMode, NodeEntry, NodeWire,
    ShapeType, TransitionDirection, TransitionType,
};

#[test]
fn tier_b1_and_b2_nodes_render_cleanly_without_nan() {
    let base = Image::filled(32, 24, [0.4, 0.6, 0.2, 1.0]);

    // 1. ColorGradeExtra: Levels + CDL + ChannelMix + LeaveColor + Replace + Limiter + Hue
    let mut cg_img = base.clone();
    let extra = ColorGradeExtra {
        hue_shift: 15.0,
        levels_on: true,
        levels_in_black: 10.0,
        levels_in_white: 240.0,
        cdl_on: true,
        channel_mix_on: true,
        balance_on: true,
        leave_color_on: true,
        replace_on: true,
        limiter_on: true,
        ..Default::default()
    };
    let mut ops = Vec::new();
    let doc_cg = NodeGraphDoc {
        nodes: vec![NodeEntry {
            id: 0,
            pos: [0.0, 0.0],
            node: {
                let mut n = DarkNode::default_color_grade();
                if let DarkNode::ColorGrade { extra: e, .. } = &mut n {
                    **e = extra;
                }
                n
            },
            custom_title: None,
        }],
        wires: Vec::new(),
       groups: Vec::new(),
       keyframes: Default::default(),
    };
    let plan_cg = DagEvaluator::build_execution_plan(&doc_cg).unwrap();
    let sig_cg = DagEvaluator::evaluate_signals(&plan_cg, 0.0, 0.0);
    crate::nodes::color::push_color_grade_gpu_ops(&doc_cg, &sig_cg, 0, &doc_cg.nodes[0].node, [32, 24], &mut ops);
    assert!(ops.len() >= 6 && ops.iter().all(FxOp::gpu_ok));
    for op in ops {
        op.apply(&mut cg_img);
    }
    assert!(cg_img.px.iter().all(|v| v.is_finite()));

    // 2. KeyerMode::ColorPass, Extract, TrackMatte
    for mode in [KeyerMode::ColorPass, KeyerMode::Extract, KeyerMode::TrackMatte] {
        let mut k = DarkNode::default_keyer();
        if let DarkNode::Keyer { mode: m, .. } = &mut k {
            *m = mode;
        }
        let doc = NodeGraphDoc {
            nodes: vec![
                NodeEntry { id: 0, pos: [0.0, 0.0], node: DarkNode::default_shape(ShapeType::LinearGradient, [32.0, 24.0], 0.0, [0.8, 0.2, 0.1, 1.0]), custom_title: None },
                NodeEntry { id: 1, pos: [100.0, 0.0], node: k, custom_title: None },
                NodeEntry { id: 2, pos: [200.0, 0.0], node: DarkNode::Output, custom_title: None },
            ],
            wires: vec![
                NodeWire { out_node: 0, out_pin: 0, in_node: 1, in_pin: 0 },
                NodeWire { out_node: 1, out_pin: 0, in_node: 2, in_pin: 0 },
            ],
            groups: Vec::new(),
            keyframes: Default::default(),
        };
        let p = DagEvaluator::build_execution_plan(&doc).unwrap();
        let sc = DagEvaluator::evaluate_signals(&p, 0.0, 0.0);
        let out = crate::node_graph::eval_doc_with_video_input(&doc, &p, &sc, 32, 24, (1.0, 1.0), 1.0, 0.0, false, |_| base.clone()).unwrap();
        assert!(out.px.iter().all(|v| v.is_finite()));
    }

    // 3. 13 DistortType Tầng B1 + ChannelBlur + Gradient shapes + RoundedCrop
    for dty in [
        DistortType::Spherize,
        DistortType::Magnify,
        DistortType::Emboss,
        DistortType::ColorEmboss,
        DistortType::DropShadow,
        DistortType::LongShadow,
        DistortType::BevelAlpha,
        DistortType::AlphaStroke,
        DistortType::Glint,
        DistortType::VolumetricRays,
        DistortType::LensFlare,
        DistortType::RoughenEdges,
        DistortType::BrushStrokes,
    ] {
        let mut dimg = base.clone();
        crate::nodes::apply_distort(&mut dimg, dty, 0.6, 0.4, [0.0, 0.0], 0.3, [1.0, 0.8, 0.2, 1.0], 45.0, false, 0.2, 1.0);
        assert!(dimg.px.iter().all(|v| v.is_finite()), "{dty:?} produced NaN");
    }

    let mut chb = base.clone();
    crate::nodes::apply_blur_sharpen(&mut chb, BlurType::ChannelBlur, 2.0, 0.0, 1.0, 0.5, BlurDimensions::Both, true, 0, [0.0, 0.0], [3.0, 0.0, 1.0, 0.0], 1.0);
    assert!(chb.px.iter().all(|v| v.is_finite()));

    for st in [ShapeType::LinearGradient, ShapeType::RadialGradient, ShapeType::FourColorGradient] {
        let g = crate::nodes::render_shape(st, [32.0, 24.0], 0.0, [1.0, 0.0, 0.0, 1.0], [0.0, 0.0], 0.0, [1.0; 4], 0.0, [0.0, 0.0, 1.0, 1.0], [0.0, 1.0, 0.0, 1.0], [1.0, 1.0, 0.0, 1.0], 30.0, 0.5, 32, 24, (1.0, 1.0));
        assert!(g.px.iter().all(|v| v.is_finite()));
    }

    // 4. Toàn bộ 49 TransitionType trong Tầng B2
    let b2 = Image::filled(32, 24, [0.1, 0.3, 0.9, 1.0]);
    for &ty in TransitionType::ALL {
        let mid = crate::nodes::apply_transition(&base, &b2, &TransitionRenderParams {
            ty,
            progress: 0.5,
            feather: 0.2,
            direction: TransitionDirection::Left,
            color: [0.9, 0.2, 0.2, 1.0],
            center: [0.5, 0.5],
            seed: 3.0,
            scale: 1.0,
        });
        assert_eq!((mid.w, mid.h), (32, 24));
        assert!(mid.px.iter().all(|v| v.is_finite()), "Transition {ty:?} NaN");
    }
}

#[test]
fn track_matte_feathered_circle_has_no_vertical_streaks() {
    use darkworks_node_graph_core::KeyerMode;
    let (w, h) = (320, 180);
    let scale_xy = (w as f32 / 1920.0, h as f32 / 1080.0);
    let base = Image::filled(w, h, [1.0, 1.0, 1.0, 1.0]);

    for spill in [0.0f32, 1.0f32] {
        let mut ky = DarkNode::default_keyer();
        if let DarkNode::Keyer { mode, spill_suppress, .. } = &mut ky {
            *mode = KeyerMode::TrackMatte;
            *spill_suppress = spill;
        }
        let mut shape = DarkNode::default_shape(ShapeType::Circle, [680.0, 680.0], 0.0, [1.0, 1.0, 1.0, 1.0]);
        if let DarkNode::ShapeGenerator { feather, .. } = &mut shape {
            *feather = 24.0;
        }
        let doc = NodeGraphDoc {
            nodes: vec![
                NodeEntry { id: 0, pos: [0.0, 0.0], node: DarkNode::VideoInput { track_name: "Auto".into() }, custom_title: None },
                NodeEntry { id: 1, pos: [0.0, 200.0], node: shape, custom_title: None },
                NodeEntry { id: 2, pos: [200.0, 0.0], node: ky, custom_title: None },
                NodeEntry { id: 3, pos: [400.0, 0.0], node: DarkNode::Output, custom_title: None },
            ],
            wires: vec![
                NodeWire { out_node: 0, out_pin: 0, in_node: 2, in_pin: 0 },
                NodeWire { out_node: 1, out_pin: 0, in_node: 2, in_pin: 1 },
                NodeWire { out_node: 2, out_pin: 0, in_node: 3, in_pin: 0 },
            ],
            groups: Vec::new(),
            keyframes: Default::default(),
        };
        let plan = DagEvaluator::build_execution_plan(&doc).unwrap();
        let sc = DagEvaluator::evaluate_signals(&plan, 0.0, 0.0);
        let out = crate::node_graph::eval_doc_with_video_input(
            &doc, &plan, &sc, w, h, scale_xy, scale_xy.0, 0.0, false, |_| base.clone(),
        )
        .unwrap();

        // Tâm hình tròn phải sáng đục hoàn toàn
        assert!(out.get(w / 2, h / 2)[3] > 0.99);
        // Phía dưới vòng tròn + feather (y >= h - 10) phải tuyệt đối sạch, không vệt sọc > 1e-4
        for y in (h - 12)..h {
            for x in 0..w {
                assert!(
                    out.get(x, y)[3] < 1e-4,
                    "Vệt sọc alpha rò rỉ tại ({x}, {y}) với spill_suppress={spill}: {}",
                    out.get(x, y)[3]
                );
            }
        }
    }
}

#[test]
fn roughen_edges_tints_border_with_selected_color() {
    use darkworks_node_graph_core::DistortType;
    let mut base = Image::new(64, 64);
    for y in 12..52 {
        for x in 12..52 {
            let i = (y * 64 + x) * 4;
            base.px[i..i + 4].copy_from_slice(&[0.5, 0.5, 0.5, 1.0]);
        }
    }

    let mut colored = base.clone();
    crate::nodes::apply_distort(
        &mut colored,
        DistortType::RoughenEdges,
        1.0,
        0.5,
        [0.0, 0.0],
        0.2,
        [1.0, 0.0, 0.0, 1.0],
        0.0,
        false,
        0.0,
        1.0,
    );

    let mut alpha_only = base.clone();
    crate::nodes::apply_distort(
        &mut alpha_only,
        DistortType::RoughenEdges,
        1.0,
        0.5,
        [0.0, 0.0],
        0.2,
        [1.0, 0.0, 0.0, 1.0],
        0.0,
        true,
        0.0,
        1.0,
    );

    let mut tinted_edge_found = false;
    for y in 0..64 {
        for x in 0..64 {
            let cp = colored.get(x, y);
            let ap = alpha_only.get(x, y);
            if cp[3] > 0.05 && cp[0] - cp[2] > 0.1 && (cp[0] - ap[0]).abs() > 0.05 {
                tinted_edge_found = true;
            }
        }
    }
    assert!(tinted_edge_found, "RoughenEdges phải tô màu viền theo Color khi Alpha Cut Only tắt");
}

#[test]
fn volumetric_rays_center_matches_across_full_and_half_px_scale() {
    use darkworks_node_graph_core::DistortType;
    let mut base = Image::filled(96, 54, [0.02, 0.02, 0.04, 1.0]);
    for y in 18..36 {
        for x in 56..76 {
            let i = (y * 96 + x) * 4;
            base.px[i..i + 4].copy_from_slice(&[1.0, 1.0, 1.0, 1.0]);
        }
    }

    let mut full_res = base.clone();
    crate::nodes::apply_distort(
        &mut full_res,
        DistortType::VolumetricRays,
        1.0,
        0.8,
        [0.0, 0.0],
        0.5,
        [1.0, 0.9, 0.7, 1.0],
        0.0,
        true,
        0.0,
        1.0,
    );

    let mut half_res = base.clone();
    crate::nodes::apply_distort(
        &mut half_res,
        DistortType::VolumetricRays,
        1.0,
        0.8,
        [0.0, 0.0],
        0.5,
        [1.0, 0.9, 0.7, 1.0],
        0.0,
        true,
        0.0,
        0.5,
    );

    let max_diff = full_res
        .px
        .iter()
        .zip(&half_res.px)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(
        max_diff < 1e-4,
        "VolumetricRays center bị lệch theo px_scale (max_diff={max_diff})"
    );
}
