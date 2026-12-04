//! Bộ điều khiển UI cho `Transition` (49 hiệu ứng 2D), `AudioReactor`, `ActionNode`, `StickyNote`, `CustomWgsl` và `Reroute`.

use egui::{ComboBox, DragValue, Grid, Ui};
use egui_snarl::NodeId;

use crate::node::{ActionScope, AudioBand, DarkNode, TransitionDirection, TransitionType};
use crate::node_controls::{btn, color_picker_rgba_ex, drag_val, text_edit_multi};
use crate::types::NodeDataType;

pub(super) fn render(node_id: NodeId, node: &mut DarkNode, node_ptr: usize, ui: &mut Ui) -> bool {
    match node {
        DarkNode::Transition {
            transition_type,
            progress,
            feather,
            direction,
            color,
            center,
            seed,
        } => {
            ComboBox::from_id_salt(("tr_type", node_ptr))
                .selected_text(transition_type.label())
                .show_ui(ui, |ui| {
                    for &ty in TransitionType::ALL {
                        ui.selectable_value(transition_type, ty, ty.label());
                    }
                });
            Grid::new(("tr_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Progress:");
                drag_val(ui, DragValue::new(progress).range(0.0..=1.0).speed(0.01));
                ui.end_row();
                ui.label("Feather:");
                drag_val(ui, DragValue::new(feather).range(0.0..=1.0).speed(0.01));
                ui.end_row();
                if transition_type.uses_direction() {
                    ui.label("Dir:");
                    ComboBox::from_id_salt(("tr_dir", node_ptr))
                        .selected_text(format!("{direction:?}"))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(direction, TransitionDirection::Left, "Left");
                            ui.selectable_value(direction, TransitionDirection::Right, "Right");
                            ui.selectable_value(direction, TransitionDirection::Up, "Up");
                            ui.selectable_value(direction, TransitionDirection::Down, "Down");
                        });
                    ui.end_row();
                }
                if transition_type.uses_color() {
                    ui.label("Color:");
                    color_picker_rgba_ex(ui, node_id, "transition.color", color);
                    ui.end_row();
                }
                if transition_type.uses_center() {
                    ui.label("Center:");
                    ui.horizontal(|ui| {
                        drag_val(ui, DragValue::new(&mut center[0]).range(0.0..=1.0).speed(0.01));
                        drag_val(ui, DragValue::new(&mut center[1]).range(0.0..=1.0).speed(0.01));
                    });
                    ui.end_row();
                }
                if transition_type.uses_seed() {
                    ui.label("Seed:");
                    drag_val(ui, DragValue::new(seed).range(0.0..=9999.0).speed(1.0));
                    ui.end_row();
                }
            });
            true
        }
        DarkNode::AudioReactor {
            band,
            multiplier,
            smooth,
            vec2_axis,
            track_name,
            threshold,
            offset,
            decay,
            shake,
        } => {
            Grid::new(("au_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Track:");
                let track_label = match track_name.as_str() {
                    "Master" | "" => "Master Mix",
                    "Linked" => "Linked Audio",
                    other => other,
                };
                ComboBox::from_id_salt(("au_track", node_ptr))
                    .selected_text(track_label)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(track_name, "Master".to_string(), "Master Mix");
                        ui.selectable_value(track_name, "Linked".to_string(), "Linked Audio");
                        for t in ["A1", "A2", "A3", "A4"] {
                            ui.selectable_value(track_name, t.to_string(), t);
                        }
                    });
                ui.end_row();
                ui.label("Band:");
                ComboBox::from_id_salt(("au_band", node_ptr))
                    .selected_text(format!("{band:?}"))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(band, AudioBand::SubBass, "SubBass");
                        ui.selectable_value(band, AudioBand::Bass, "Bass");
                        ui.selectable_value(band, AudioBand::LowMid, "LowMid");
                        ui.selectable_value(band, AudioBand::HighMid, "HighMid");
                        ui.selectable_value(band, AudioBand::Treble, "Treble");
                        ui.selectable_value(band, AudioBand::MasterPeak, "MasterPeak");
                    });
                ui.end_row();
                ui.label("Mult:");
                drag_val(ui, DragValue::new(multiplier).range(0.1..=10.0).speed(0.05));
                ui.end_row();
                ui.label("Offset:");
                drag_val(ui, DragValue::new(offset).range(-10.0..=10.0).speed(0.05));
                ui.end_row();
                ui.label("Thresh:");
                drag_val(ui, DragValue::new(threshold).range(0.0..=0.95).speed(0.01));
                ui.end_row();
                ui.label("Smooth:");
                drag_val(ui, DragValue::new(smooth).range(0.0..=1.0).speed(0.01));
                ui.end_row();
                ui.label("Decay:");
                drag_val(ui, DragValue::new(decay).range(0.0..=1.0).speed(0.01));
                ui.end_row();
                ui.label("Vec2 X/Y:");
                ui.horizontal(|ui| {
                    drag_val(ui, DragValue::new(&mut vec2_axis[0]).speed(1.0));
                    drag_val(ui, DragValue::new(&mut vec2_axis[1]).speed(1.0));
                });
                ui.end_row();
                ui.label("Shake:");
                ui.checkbox(shake, "± Oscillate");
                ui.end_row();
            });
            true
        }
        DarkNode::ActionNode { is_running, scope, .. } => {
            Grid::new(("act_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Scope:");
                ComboBox::from_id_salt(("act_scope", node_ptr))
                    .selected_text(format!("{scope:?}"))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(scope, ActionScope::MarkedInOut, "Marked In/Out");
                        ui.selectable_value(scope, ActionScope::SelectedClips, "Selected Clips");
                        ui.selectable_value(scope, ActionScope::TrackV1, "Track V1");
                        ui.selectable_value(scope, ActionScope::TrackV2, "Track V2");
                        ui.selectable_value(scope, ActionScope::AllTracks, "All Tracks");
                    });
                ui.end_row();
            });
            let btn_text = if *is_running { "⏳ Running..." } else { "▶ RUN WORKFLOW" };
            if btn(ui, btn_text).clicked() {
                *is_running = !*is_running;
            }
            true
        }
        DarkNode::StickyNote { content, .. } => {
            text_edit_multi(ui, content);
            true
        }
        DarkNode::CustomWgsl { code, .. } => {
            ui.label("WGSL Fragment:");
            text_edit_multi(ui, code);
            true
        }
        DarkNode::Reroute { data_type } => {
            ComboBox::from_id_salt(("reroute_ty", node_ptr))
                .width(92.0)
                .selected_text(data_type.name())
                .show_ui(ui, |ui| {
                    for ty in [
                        NodeDataType::Any,
                        NodeDataType::Texture,
                        NodeDataType::Scalar,
                        NodeDataType::Vec2,
                        NodeDataType::AudioFloat,
                    ] {
                        ui.selectable_value(data_type, ty, ty.name());
                    }
                });
            true
        }
        _ => false,
    }
}
