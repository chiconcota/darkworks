//! Quick Search Popup (`Tab`) ngay trên Canvas Node Graph để chèn nhanh Atomic Nodes & Presets.

use darkworks_node_graph::{
    ActionScope, AudioBand, BlendMode, BlurType, DarkNode, DistortType, NodeDataType, ShapeType,
    TimeMode, TransitionType,
};
use darkworks_node_graph_core::PresetCatalogEntry;
use egui::{Color32, Key, Pos2, RichText, Ui, pos2, vec2};

use super::node_graph::NodeGraphState;
use super::node_graph_presets::PresetApplyMode;

#[derive(Debug, Clone, Default)]
pub struct QuickSearchState {
    pub open: bool,
    pub query: String,
    pub selected_idx: usize,
    pub spawn_graph_pos: Pos2,
    pub popup_screen_pos: Pos2,
    pub focus_input: bool,
}

enum QuickSearchItem<'a> {
    Atomic {
        badge: &'static str,
        badge_color: Color32,
        title: &'static str,
        subtitle: &'static str,
        build: fn() -> DarkNode,
    },
    Preset(&'a PresetCatalogEntry),
}

fn atomic_catalog() -> Vec<QuickSearchItem<'static>> {
    fn c_gen() -> Color32 { Color32::from_rgb(29, 78, 216) }
    fn c_fx() -> Color32 { Color32::from_rgb(13, 148, 136) }
    fn c_comp() -> Color32 { Color32::from_rgb(124, 58, 237) }
    fn c_sig() -> Color32 { Color32::from_rgb(21, 128, 61) }
    fn c_util() -> Color32 { Color32::from_rgb(71, 85, 105) }

    vec![
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_gen(),
            title: "Video Input",
            subtitle: "Nguồn khung hình từ Clip / Track V1..V4",
            build: || DarkNode::VideoInput { track_name: "Auto".to_string() },
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_gen(),
            title: "Text Generator",
            subtitle: "Sinh chữ động kèm viền & căn lề",
            build: || DarkNode::default_text("Tiêu đề mới"),
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_gen(),
            title: "Shape / Solid Matte",
            subtitle: "Hình hộp bo góc, hình tròn, solid matte",
            build: || DarkNode::default_shape(ShapeType::RoundedRectangle, [400.0, 100.0], 10.0, [0.0, 0.8, 1.0, 1.0]),
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_gen(),
            title: "Time Driver",
            subtitle: "Linear / SineLoop / PingPong / Clip 0→1",
            build: || DarkNode::default_time_driver(1.0, TimeMode::Linear),
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_fx(),
            title: "Color Grade (Lumetri / Look / Curves)",
            subtitle: "Chỉnh màu, Split Tone, Look, Wheels & Curves",
            build: DarkNode::default_color_grade,
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_fx(),
            title: "Blur / Sharpen",
            subtitle: "Gaussian, Box, Directional, Bokeh Bloom, Radial Zoom",
            build: || DarkNode::default_blur(BlurType::Gaussian, 12.0, 0.0, 1.0),
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_fx(),
            title: "Distort / Lens / Stylize",
            subtitle: "Vignette, Chromatic, Ripple, Twirl, Pixelate, Noise",
            build: || DarkNode::default_distort(DistortType::RippleWave, 0.5, 1.0, [0.5, 0.5]),
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_fx(),
            title: "Ultra Keyer Pro",
            subtitle: "Tách phông xanh ChromaKey / LumaKey 3-pass GPU",
            build: DarkNode::default_keyer,
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_comp(),
            title: "Transform 2D",
            subtitle: "Move, Scale Uniform, Rotate, Skew, Flip H/V (GPU)",
            build: DarkNode::default_transform,
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_comp(),
            title: "Crop / Mask",
            subtitle: "Cắt viền 4 cạnh & làm mềm feather",
            build: || DarkNode::CropMask { top: 0.0, bottom: 0.0, left: 0.0, right: 0.0, feather: 0.0 },
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_comp(),
            title: "Blend / Mix (27 Modes)",
            subtitle: "Hòa trộn Background + Foreground + Mask",
            build: || DarkNode::Blend { mode: BlendMode::Normal, opacity: 1.0 },
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_comp(),
            title: "Transition",
            subtitle: "Dissolve, Wipe, Push, Iris, ZoomPush, BlurDissolve",
            build: || DarkNode::default_transition(TransitionType::CrossDissolve, 0.5, 0.1),
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_sig(),
            title: "Audio Reactor (Beat-Sync)",
            subtitle: "RMS Peak, Threshold, Offset, Causal Decay & Shake Out",
            build: || DarkNode::default_audio_reactor(AudioBand::Bass, 1.5, 0.2),
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_sig(),
            title: "Action Node",
            subtitle: "Áp đồ thị hàng loạt theo ApplyScope",
            build: || DarkNode::ActionNode {
                name: "Batch Apply".to_string(),
                scope: ActionScope::MarkedInOut,
                is_running: false,
            },
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_util(),
            title: "Custom WGSL Shader",
            subtitle: "Viết code fragment shader WGSL JIT trên GPU",
            build: || DarkNode::CustomWgsl {
                name: "Custom Filter".to_string(),
                code: "@fragment\nfn fs_main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {\n    let c = textureSample(src_tex, src_samp, uv);\n    return vec4<f32>(vec3<f32>(c.a) - c.rgb, c.a);\n}".to_string(),
            },
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_util(),
            title: "Sticky Note",
            subtitle: "Thẻ ghi chú trên Canvas",
            build: || DarkNode::StickyNote {
                title: "Ghi chú".to_string(),
                content: "Nội dung...".to_string(),
                color_idx: 0,
            },
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_util(),
            title: "Reroute Dot",
            subtitle: "Chấm bẻ góc dây nối",
            build: || DarkNode::Reroute { data_type: NodeDataType::Any },
        },
        QuickSearchItem::Atomic {
            badge: "NODE",
            badge_color: c_util(),
            title: "Final Output",
            subtitle: "Đầu ra khung hình cuối cùng",
            build: || DarkNode::Output,
        },
    ]
}

pub fn handle_tab_and_popup(
    ui: &mut Ui,
    state: &mut NodeGraphState,
    canvas_rect: egui::Rect,
    is_typing: bool,
    presets: &[PresetCatalogEntry],
    apply_mode: PresetApplyMode,
) {
    let qs_id = egui::Id::unique("darkworks-node-quick-search");
    let mut qs = ui.ctx().data(|d| d.get_temp::<QuickSearchState>(qs_id)).unwrap_or_default();

    let pointer_in_canvas = ui
        .input(|i| i.pointer.latest_pos())
        .is_some_and(|p| canvas_rect.contains(p));
    if !qs.open && !is_typing && pointer_in_canvas && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Tab)) {
        let ptr = ui.input(|i| i.pointer.latest_pos()).unwrap_or(canvas_rect.center());
        let gpos = if state.current_to_global.scaling > 0.001 {
            state.current_to_global.inverse() * ptr
        } else {
            Pos2::new(200.0, 140.0)
        };
        qs.open = true;
        qs.query.clear();
        qs.selected_idx = 0;
        qs.spawn_graph_pos = gpos;
        qs.popup_screen_pos = pos2(
            ptr.x.clamp(canvas_rect.min.x + 8.0, (canvas_rect.max.x - 370.0).max(canvas_rect.min.x + 8.0)),
            ptr.y.clamp(canvas_rect.min.y + 8.0, (canvas_rect.max.y - 290.0).max(canvas_rect.min.y + 8.0)),
        );
        qs.focus_input = true;
    }

    if !qs.open {
        ui.ctx().data_mut(|d| d.insert_temp(qs_id, qs));
        return;
    }

    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
        qs.open = false;
        ui.ctx().data_mut(|d| d.insert_temp(qs_id, qs));
        return;
    }

    let q_lower = qs.query.trim().to_ascii_lowercase();
    let atomics = atomic_catalog();
    let mut results: Vec<QuickSearchItem<'_>> = atomics
        .into_iter()
        .filter(|it| match it {
            QuickSearchItem::Atomic { title, subtitle, .. } => {
                q_lower.is_empty()
                    || title.to_ascii_lowercase().contains(&q_lower)
                    || subtitle.to_ascii_lowercase().contains(&q_lower)
            }
            QuickSearchItem::Preset(_) => false,
        })
        .collect();
    for p in presets {
        if p.matches_query(&q_lower) {
            results.push(QuickSearchItem::Preset(p));
        }
    }
    if results.len() > 24 {
        results.truncate(24);
    }
    if results.is_empty() {
        qs.selected_idx = 0;
    } else if qs.selected_idx >= results.len() {
        qs.selected_idx = results.len() - 1;
    }

    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::ArrowDown)) && !results.is_empty() {
        qs.selected_idx = (qs.selected_idx + 1) % results.len();
    }
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::ArrowUp)) && !results.is_empty() {
        qs.selected_idx = if qs.selected_idx == 0 { results.len() - 1 } else { qs.selected_idx - 1 };
    }
    let enter_commit = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Enter));

    let mut chosen_idx: Option<usize> = enter_commit.then_some(qs.selected_idx).filter(|&i| i < results.len());

    let area_resp = egui::Area::new(egui::Id::unique("darkworks-quick-search-popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(qs.popup_screen_pos)
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style())
                .fill(Color32::from_rgb(22, 27, 38))
                .stroke(egui::Stroke::new(1.5, Color32::from_rgb(0, 210, 255)))
                .corner_radius(8.0)
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.set_width(355.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("⚡ Quick Search (Tab)")
                                .strong()
                                .small()
                                .color(Color32::from_rgb(0, 210, 255)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new("↑↓ Enter · Esc").weak().small());
                        });
                    });
                    let edit = ui.add(
                        egui::TextEdit::singleline(&mut qs.query)
                            .hint_text("Gõ tên Node hoặc Preset (vd: glow, teal, blur)...")
                            .desired_width(f32::INFINITY),
                    );
                    if qs.focus_input {
                        edit.request_focus();
                        qs.focus_input = false;
                    }
                    ui.add_space(4.0);
                    if results.is_empty() {
                        ui.label(RichText::new("Không tìm thấy Node hoặc Preset phù hợp").weak().small());
                    } else {
                        egui::ScrollArea::vertical().max_height(215.0).show(ui, |ui| {
                            for (idx, item) in results.iter().enumerate() {
                                let is_sel = idx == qs.selected_idx;
                                let (badge, bc, title, sub) = match item {
                                    QuickSearchItem::Atomic { badge, badge_color, title, subtitle, .. } => {
                                        (*badge, *badge_color, *title, *subtitle)
                                    }
                                    QuickSearchItem::Preset(p) => (
                                        "PRESET",
                                        Color32::from_rgb(2, 132, 199),
                                        p.name.as_str(),
                                        p.category.as_str(),
                                    ),
                                };
                                let row_bg = if is_sel { Color32::from_rgb(30, 45, 66) } else { Color32::TRANSPARENT };
                                let resp = egui::Frame::NONE
                                    .fill(row_bg)
                                    .corner_radius(4.0)
                                    .inner_margin(vec2(6.0, 4.0))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            egui::Frame::NONE
                                                .fill(bc)
                                                .corner_radius(3.0)
                                                .inner_margin(vec2(5.0, 1.0))
                                                .show(ui, |ui| {
                                                    ui.label(RichText::new(badge).strong().size(9.5).color(Color32::WHITE));
                                                });
                                            ui.vertical(|ui| {
                                                ui.label(RichText::new(title).strong().size(12.0));
                                                ui.label(RichText::new(sub).weak().size(10.0));
                                            });
                                        });
                                    })
                                    .response
                                    .interact(egui::Sense::click());
                                if resp.hovered() {
                                    qs.selected_idx = idx;
                                }
                                if resp.clicked() {
                                    chosen_idx = Some(idx);
                                }
                            }
                        });
                    }
                });
        });

    if let Some(idx) = chosen_idx
        && let Some(item) = results.get(idx)
    {
        match item {
            QuickSearchItem::Atomic { title, build, .. } => {
                state.push_undo();
                state.snarl.insert_node(qs.spawn_graph_pos, build());
                state.status_message = format!("✔ Đã chèn Node '{title}'");
            }
            QuickSearchItem::Preset(p) => {
                super::node_graph_presets::apply_graph_doc(state, &p.doc, &p.name, apply_mode);
            }
        }
        qs.open = false;
    } else if area_resp.response.clicked_elsewhere() {
        qs.open = false;
    }

    ui.ctx().data_mut(|d| d.insert_temp(qs_id, qs));
}
