//! Kho Micro-Presets đóng gói từ 18 Atomic Nodes (Blur, Distort, Keyer, Transform, Overlay, Transitions).

use crate::doc::{NodeEntry, NodeGraphDoc, NodeWire, VisualGroupDoc};
use crate::node::{
    AudioBand, BlendMode, BlurType, DarkNode, DistortType, ShapeType, TimeMode, TransitionType,
};
use crate::preset_library::{PresetCatalogEntry, PresetSource, single_filter_doc};

fn micro_fx_entry(
    id: &str,
    name: &str,
    category: &str,
    description: &str,
    aliases: &[&str],
    doc: NodeGraphDoc,
) -> PresetCatalogEntry {
    PresetCatalogEntry {
        id: id.to_string(),
        name: name.to_string(),
        category: category.to_string(),
        source: PresetSource::MicroFx,
        description: description.to_string(),
        aliases: aliases.iter().map(|s| (*s).to_string()).collect(),
        doc,
    }
}

fn transition_doc(transition_type: TransitionType) -> NodeGraphDoc {
    NodeGraphDoc {
        nodes: vec![
            NodeEntry {
                id: 0,
                pos: [60.0, 80.0],
                node: DarkNode::VideoInput { track_name: "All Below".to_string() },
                custom_title: Some("Clip A".to_string()),
            },
            NodeEntry {
                id: 1,
                pos: [60.0, 230.0],
                node: DarkNode::VideoInput { track_name: "Auto".to_string() },
                custom_title: Some("Clip B".to_string()),
            },
            NodeEntry {
                id: 2,
                pos: [60.0, 380.0],
                node: DarkNode::TimeDriver {
                    speed: 0.5,
                    mode: TimeMode::Clip01,
                    amplitude: 1.0,
                    offset: 0.0,
                    vec2_axis: [0.0, 0.0],
                },
                custom_title: Some("Progress 0→1".to_string()),
            },
            NodeEntry {
                id: 3,
                pos: [360.0, 170.0],
                node: DarkNode::default_transition(transition_type, 0.5, 0.1),
                custom_title: None,
            },
            NodeEntry { id: 4, pos: [650.0, 170.0], node: DarkNode::Output, custom_title: None },
        ],
        wires: vec![
            NodeWire { out_node: 0, out_pin: 0, in_node: 3, in_pin: 0 },
            NodeWire { out_node: 1, out_pin: 0, in_node: 3, in_pin: 1 },
            NodeWire { out_node: 2, out_pin: 0, in_node: 3, in_pin: 2 },
            NodeWire { out_node: 3, out_pin: 0, in_node: 4, in_pin: 0 },
        ],
        groups: Vec::new(),
    }
}

/// Kho Micro-Presets đóng gói các hiệu ứng phổ biến của FilmCraft sang chuẩn `DarkNode`.
#[must_use]
pub fn micro_fx_presets() -> Vec<PresetCatalogEntry> {
    let mut entries = vec![
        micro_fx_entry(
            "fx.gaussian_blur",
            "Gaussian Soft Blur",
            "Blur & Glow",
            "Làm mờ Gaussian mượt mà theo chuẩn GPU",
            &["gaussian_blur", "blur", "soft"],
            single_filter_doc(DarkNode::default_blur(BlurType::Gaussian, 28.0, 0.0, 1.0)),
        ),
        micro_fx_entry(
            "fx.directional_blur",
            "Directional Speed Blur",
            "Blur & Glow",
            "Làm mờ chuyển động theo hướng góc tùy chỉnh",
            &["directional_blur", "motion blur"],
            single_filter_doc(DarkNode::default_blur(BlurType::Directional, 32.0, 0.0, 1.0)),
        ),
        micro_fx_entry(
            "fx.radial_zoom_blur",
            "Radial Zoom Blur",
            "Blur & Glow",
            "Làm mờ tỏa tia hướng tâm tốc độ cao",
            &["radial_blur", "zoom blur"],
            single_filter_doc(DarkNode::default_blur(BlurType::RadialZoom, 32.0, 0.0, 1.0)),
        ),
        micro_fx_entry(
            "fx.bokeh_glow",
            "Bokeh Bloom Glow",
            "Blur & Glow",
            "Tỏa sáng vùng highlights điện ảnh kiểu Bokeh",
            &["glow", "bloom", "vr_glow"],
            single_filter_doc(DarkNode::default_blur(BlurType::BokehBloom, 24.0, 0.0, 1.4)),
        ),
        micro_fx_entry(
            "fx.unsharp_crisp",
            "Unsharp Crisp",
            "Blur & Glow",
            "Tăng độ nét chi tiết hình ảnh",
            &["sharpen", "unsharp_mask"],
            single_filter_doc(DarkNode::default_blur(BlurType::UnsharpMask, 12.0, 0.0, 1.4)),
        ),
        micro_fx_entry(
            "fx.soft_vignette",
            "Soft Vignette",
            "Distort & Stylize",
            "Tối bốn góc tập trung ánh nhìn vào tâm khung hình",
            &["vignette", "lens vignette"],
            single_filter_doc(DarkNode::default_distort(DistortType::Vignette, 0.65, 0.85, [0.5, 0.5])),
        ),
        micro_fx_entry(
            "fx.chromatic_aberration",
            "Chromatic Aberration RGB",
            "Distort & Stylize",
            "Tách viền sắc sai RGB kiểu ống kính quang học / Glitch",
            &["chromatic", "glitch", "rgb split"],
            single_filter_doc(DarkNode::default_distort(DistortType::ChromaticAberration, 0.55, 1.0, [0.5, 0.5])),
        ),
        micro_fx_entry(
            "fx.retro_pixelate",
            "Retro Pixelate",
            "Distort & Stylize",
            "Khảm ô vuông Mosaic / Pixelate",
            &["mosaic", "pixelate", "censor"],
            single_filter_doc(DarkNode::default_distort(DistortType::Pixelate, 0.45, 1.0, [0.5, 0.5])),
        ),
        micro_fx_entry(
            "fx.film_noise_grain",
            "Film Noise Grain",
            "Distort & Stylize",
            "Hạt nhiễu phim nhựa tự nhiên trên GPU",
            &["noise", "grain", "film grain"],
            single_filter_doc(DarkNode::default_distort(DistortType::NoiseGrain, 0.35, 1.0, [0.5, 0.5])),
        ),
        micro_fx_entry(
            "fx.liquid_ripple",
            "Liquid Ripple Wave",
            "Distort & Stylize",
            "Gợn sóng mặt nước / biến dạng sóng sin",
            &["wave_warp", "ripple"],
            single_filter_doc(DarkNode::default_distort(DistortType::RippleWave, 0.50, 1.0, [0.5, 0.5])),
        ),
        micro_fx_entry(
            "fx.turbulent_heat",
            "Turbulent Heat",
            "Distort & Stylize",
            "Biến dạng khí nóng / nhiễu FBM liên tục",
            &["turbulent_displace", "displace"],
            single_filter_doc(DarkNode::default_distort(DistortType::TurbulentDisplace, 0.45, 1.0, [0.5, 0.5])),
        ),
        micro_fx_entry(
            "fx.edge_sketch",
            "Edge Sketch",
            "Distort & Stylize",
            "Tìm nét viền Sobel kiểu phác thảo",
            &["find_edges", "edges", "sketch"],
            single_filter_doc(DarkNode::default_distort(DistortType::FindEdges, 0.85, 1.0, [0.5, 0.5])),
        ),
        micro_fx_entry(
            "fx.twirl_vortex",
            "Twirl Vortex",
            "Distort & Stylize",
            "Xoáy tâm hình ảnh",
            &["twirl", "swirl"],
            single_filter_doc(DarkNode::default_distort(DistortType::Twirl, 0.55, 0.75, [0.5, 0.5])),
        ),
        micro_fx_entry(
            "fx.fisheye_wide",
            "Fisheye Wide",
            "Distort & Stylize",
            "Ống kính mắt cá góc rộng",
            &["fisheye", "lens_distortion"],
            single_filter_doc(DarkNode::default_distort(DistortType::FishEye, 0.55, 0.9, [0.5, 0.5])),
        ),
        micro_fx_entry(
            "fx.mirror_split",
            "Mirror Split",
            "Distort & Stylize",
            "Đối xứng gương qua trục giữa",
            &["mirror", "reflect"],
            single_filter_doc(DarkNode::default_distort(DistortType::Mirror, 0.5, 1.0, [0.5, 0.5])),
        ),
        micro_fx_entry(
            "fx.chroma_key_green",
            "Ultra Key Green Pro",
            "Keyer & Matte",
            "Tách phông xanh lá Y'CbCr 3-pass + Spill Suppress trên GPU",
            &["ultra_key", "chroma key", "green screen"],
            single_filter_doc(DarkNode::default_keyer()),
        ),
        micro_fx_entry(
            "fx.inverted_negative",
            "Inverted Negative",
            "Color Grade / Stylize",
            "Đảo ngược màu âm bản tức thì",
            &["invert"],
            single_filter_doc({
                let mut n = DarkNode::default_color_grade();
                if let DarkNode::ColorGrade { invert, .. } = &mut n {
                    *invert = true;
                }
                n
            }),
        ),
        micro_fx_entry(
            "fx.flip_horizontal",
            "Flip Horizontal",
            "Transform & Motion",
            "Lật ngang khung hình",
            &["horizontal_flip", "mirror"],
            single_filter_doc({
                let mut n = DarkNode::default_transform();
                if let DarkNode::Transform2D { flip_h, .. } = &mut n {
                    *flip_h = true;
                }
                n
            }),
        ),
        micro_fx_entry(
            "fx.flip_vertical",
            "Flip Vertical",
            "Transform & Motion",
            "Lật dọc khung hình",
            &["vertical_flip"],
            single_filter_doc({
                let mut n = DarkNode::default_transform();
                if let DarkNode::Transform2D { flip_v, .. } = &mut n {
                    *flip_v = true;
                }
                n
            }),
        ),
        micro_fx_entry(
            "fx.smooth_zoom_in",
            "Smooth Zoom In (Clip 0→1)",
            "Transform & Motion",
            "Phóng to nhẹ 1.0 → 1.25 theo suốt chiều dài Clip",
            &["ken burns", "zoom", "transform"],
            NodeGraphDoc {
                nodes: vec![
                    NodeEntry {
                        id: 0,
                        pos: [60.0, 100.0],
                        node: DarkNode::VideoInput { track_name: "Auto".to_string() },
                        custom_title: None,
                    },
                    NodeEntry {
                        id: 1,
                        pos: [60.0, 280.0],
                        node: DarkNode::TimeDriver {
                            speed: 1.0,
                            mode: TimeMode::Clip01,
                            amplitude: 0.25,
                            offset: 1.0,
                            vec2_axis: [0.0, 0.0],
                        },
                        custom_title: Some("Clip 0→1 Zoom".to_string()),
                    },
                    NodeEntry { id: 2, pos: [350.0, 140.0], node: DarkNode::default_transform(), custom_title: None },
                    NodeEntry { id: 3, pos: [650.0, 140.0], node: DarkNode::Output, custom_title: None },
                ],
                wires: vec![
                    NodeWire { out_node: 0, out_pin: 0, in_node: 2, in_pin: 0 },
                    NodeWire { out_node: 1, out_pin: 0, in_node: 2, in_pin: 2 },
                    NodeWire { out_node: 2, out_pin: 0, in_node: 3, in_pin: 0 },
                ],
                groups: Vec::new(),
            },
        ),
        micro_fx_entry(
            "fx.audio_bass_shake",
            "Audio Bass Beat Zoom",
            "Audio Reactive FX",
            "Zoom nảy theo nhịp trống Bass bằng AudioReactor Offset 1.0",
            &["beat sync", "capcut", "audio zoom"],
            NodeGraphDoc {
                nodes: vec![
                    NodeEntry {
                        id: 0,
                        pos: [60.0, 100.0],
                        node: DarkNode::VideoInput { track_name: "Auto".to_string() },
                        custom_title: None,
                    },
                    NodeEntry {
                        id: 1,
                        pos: [60.0, 280.0],
                        node: DarkNode::default_audio_reactor(AudioBand::Bass, 0.35, 0.25),
                        custom_title: None,
                    },
                    NodeEntry { id: 2, pos: [360.0, 140.0], node: DarkNode::default_transform(), custom_title: None },
                    NodeEntry { id: 3, pos: [660.0, 140.0], node: DarkNode::Output, custom_title: None },
                ],
                wires: vec![
                    NodeWire { out_node: 0, out_pin: 0, in_node: 2, in_pin: 0 },
                    NodeWire { out_node: 1, out_pin: 0, in_node: 2, in_pin: 2 },
                    NodeWire { out_node: 2, out_pin: 0, in_node: 3, in_pin: 0 },
                ],
                groups: Vec::new(),
            },
        ),
        micro_fx_entry(
            "fx.lower_third_pill",
            "Lower Third Pill Box",
            "Overlay & Text",
            "Khung hộp bo góc Cyan + Chữ tiêu đề đặt ở cạnh dưới",
            &["lower third", "title", "banner"],
            NodeGraphDoc {
                nodes: vec![
                    NodeEntry {
                        id: 0,
                        pos: [80.0, 80.0],
                        node: DarkNode::default_shape(
                            ShapeType::RoundedRectangle,
                            [680.0, 74.0],
                            14.0,
                            [0.0, 0.78, 0.98, 0.92],
                        ),
                        custom_title: Some("Banner BG".to_string()),
                    },
                    NodeEntry {
                        id: 1,
                        pos: [80.0, 260.0],
                        node: DarkNode::default_text("DARKWORKS TITLE"),
                        custom_title: Some("Title Text".to_string()),
                    },
                    NodeEntry {
                        id: 2,
                        pos: [380.0, 160.0],
                        node: DarkNode::Blend { mode: BlendMode::Normal, opacity: 1.0 },
                        custom_title: None,
                    },
                    NodeEntry { id: 3, pos: [640.0, 160.0], node: DarkNode::Output, custom_title: None },
                ],
                wires: vec![
                    NodeWire { out_node: 0, out_pin: 0, in_node: 2, in_pin: 0 },
                    NodeWire { out_node: 1, out_pin: 0, in_node: 2, in_pin: 1 },
                    NodeWire { out_node: 2, out_pin: 0, in_node: 3, in_pin: 0 },
                ],
                groups: vec![VisualGroupDoc {
                    id: 1,
                    title: "Lower Third".to_string(),
                    min: [55.0, 40.0],
                    max: [610.0, 420.0],
                    color_rgba: [14, 165, 233, 45],
                    is_locked: false,
                }],
            },
        ),
        micro_fx_entry(
            "tr.cross_dissolve",
            "Cross Dissolve (2s)",
            "Transitions",
            "Chuyển cảnh hòa tan mượt Film Dissolve",
            &["cross_dissolve", "fade", "film_dissolve"],
            transition_doc(TransitionType::CrossDissolve),
        ),
        micro_fx_entry(
            "tr.linear_wipe",
            "Linear Wipe (2s)",
            "Transitions",
            "Chuyển cảnh quét đường thẳng",
            &["linear_wipe", "wipe"],
            transition_doc(TransitionType::LinearWipe),
        ),
        micro_fx_entry(
            "tr.zoom_push",
            "Zoom Push (2s)",
            "Transitions",
            "Chuyển cảnh lao zoom có motion blur",
            &["zoom", "motion_camera"],
            transition_doc(TransitionType::ZoomPush),
        ),
        micro_fx_entry(
            "tr.blur_dissolve",
            "Blur Dissolve (2s)",
            "Transitions",
            "Chuyển cảnh làm mờ chéo",
            &["blur_dissolve"],
            transition_doc(TransitionType::BlurDissolve),
        ),
    ];

    if let Some(lt) = entries.iter_mut().find(|e| e.id == "fx.lower_third_pill") {
        for n in &mut lt.doc.nodes {
            match &mut n.node {
                DarkNode::ShapeGenerator { position, .. } => *position = [0.0, 0.34],
                DarkNode::TextGenerator { position, font_size, color, .. } => {
                    *position = [0.0, 0.34];
                    *font_size = 34.0;
                    *color = [0.04, 0.06, 0.10, 1.0];
                }
                _ => {}
            }
        }
    }
    entries
}
