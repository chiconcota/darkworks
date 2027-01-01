//! Điều khiển tham số cho từng loại node của Workflow Graph (riêng hoàn toàn với Effect Graph).
//!
//! Hàm [`show`] chỉ trả về `true` khi một control thực sự thay đổi giá trị, để viewer biết có cần
//! đẩy ảnh chụp Undo hay không.

use std::ops::RangeInclusive;

use darkworks_node_graph_core::ActionScope;
use darkworks_workflow_core::{RangeEditMode, WorkflowNode};
use egui::{DragValue, RichText, TextEdit, Ui};
use egui_snarl::NodeId;

/// Toàn bộ `ActionScope` theo thứ tự hiển thị trong dropdown.
const SCOPES: [ActionScope; 5] = [
    ActionScope::MarkedInOut,
    ActionScope::SelectedClips,
    ActionScope::TrackV1,
    ActionScope::TrackV2,
    ActionScope::AllTracks,
];

fn scope_label(scope: ActionScope) -> &'static str {
    match scope {
        ActionScope::MarkedInOut => "Marked In/Out",
        ActionScope::SelectedClips => "Selected Clips",
        ActionScope::TrackV1 => "Track V1",
        ActionScope::TrackV2 => "Track V2",
        ActionScope::AllTracks => "All Tracks",
    }
}

/// Danh sách preset FX (id, tên) lấy từ `darkworks_node_graph_core::system_presets()`, cache trong
/// bộ nhớ tạm của egui.
fn preset_choices(ctx: &egui::Context) -> Vec<(String, String)> {
    let id = egui::Id::unique("darkworks-workflow-fx-preset-choices");
    ctx.data_mut(|d| {
        d.get_temp_mut_or_insert_with(id, || {
            darkworks_node_graph_core::system_presets()
                .into_iter()
                .map(|entry| (entry.id, entry.name))
                .collect::<Vec<_>>()
        })
        .clone()
    })
}

/// Vẽ các control của một node; trả về `true` nếu node bị thay đổi.
pub fn show(node_id: NodeId, node: &mut WorkflowNode, ui: &mut Ui) -> bool {
    let before = node.clone();
    ui.push_id(("wf-controls", node_id.0), |ui| match node {
        WorkflowNode::TimelineSource { scope } => {
            egui::ComboBox::from_id_salt("scope")
                .selected_text(scope_label(*scope))
                .width(150.0)
                .show_ui(ui, |ui| {
                    for candidate in SCOPES {
                        ui.selectable_value(scope, candidate, scope_label(candidate));
                    }
                });
        }
        WorkflowNode::ReadAudio | WorkflowNode::SplitAtRanges | WorkflowNode::CloseGaps | WorkflowNode::ClearClipFx => {
            ui.label(RichText::new("Không có tham số").weak().small());
        }
        WorkflowNode::FxPreset { preset_id } => {
            let choices = preset_choices(ui.ctx());
            let selected = if preset_id.is_empty() { "(chọn preset)".to_string() } else { preset_id.clone() };
            egui::ComboBox::from_id_salt("fx-preset")
                .selected_text(selected)
                .width(190.0)
                .show_ui(ui, |ui| {
                    for (id, name) in &choices {
                        ui.selectable_value(preset_id, id.clone(), format!("{id} — {name}"));
                    }
                });
        }
        WorkflowNode::SilenceDetector { threshold_db, min_silence_sec, padding_sec } => {
            ui.horizontal(|ui| {
                ui.label("Ngưỡng (dB):");
                ui.add(DragValue::new(threshold_db).range(-90.0..=0.0).speed(0.5));
            });
            ui.horizontal(|ui| {
                ui.label("Im lặng tối thiểu (s):");
                ui.add(DragValue::new(min_silence_sec).range(0.01..=30.0).speed(0.02));
            });
            ui.horizontal(|ui| {
                ui.label("Đệm (s):");
                ui.add(DragValue::new(padding_sec).range(0.0..=5.0).speed(0.01));
            });
        }
        WorkflowNode::CutRanges { mode } => {
            egui::ComboBox::from_id_salt("cut-mode").selected_text(mode.label()).width(140.0).show_ui(ui, |ui| {
                ui.selectable_value(mode, RangeEditMode::RippleDelete, RangeEditMode::RippleDelete.label());
                ui.selectable_value(mode, RangeEditMode::Lift, RangeEditMode::Lift.label());
            });
        }
        WorkflowNode::ApplyFxPreset { chain } => {
            ui.checkbox(chain, "Chain nối tiếp FX hiện có");
        }
        WorkflowNode::AddOverlayFxClip { name, duration_sec } => {
            ui.horizontal(|ui| {
                ui.label("Tên:");
                ui.add(TextEdit::singleline(name).desired_width(130.0));
            });
            ui.horizontal(|ui| {
                ui.label("Thời lượng (s):");
                ui.add(DragValue::new(duration_sec).range(0.1..=600.0).speed(0.1));
            });
        }
        WorkflowNode::AddTextClip { text, start_sec, duration_sec } => {
            ui.horizontal(|ui| {
                ui.label("Nội dung:");
                ui.add(TextEdit::singleline(text).desired_width(140.0));
            });
            ui.horizontal(|ui| {
                ui.label("Bắt đầu (s):");
                ui.add(DragValue::new(start_sec).range(0.0..=36000.0).speed(0.1));
            });
            ui.horizontal(|ui| {
                ui.label("Thời lượng (s):");
                ui.add(DragValue::new(duration_sec).range(0.1..=36000.0).speed(0.1));
            });
        }
        WorkflowNode::AddMarkers { name } => {
            ui.horizontal(|ui| {
                ui.label("Tên marker:");
                ui.add(TextEdit::singleline(name).desired_width(140.0));
            });
        }
        WorkflowNode::BatchClipProps { enabled, speed, name, gain_db } => {
            let label = match *enabled {
                None => "Enabled: (none)",
                Some(true) => "Enabled: Yes",
                Some(false) => "Enabled: No",
            };
            if ui.button(label).on_hover_text("Bấm để đổi: (none) → Yes → No → (none)").clicked() {
                *enabled = match *enabled {
                    None => Some(true),
                    Some(true) => Some(false),
                    Some(false) => None,
                };
            }
            optional_f64(ui, "Tốc độ", speed, 1.0, 0.1..=16.0, "×");
            optional_string(ui, "Tên clip", name);
            optional_f64(ui, "Gain (dB)", gain_db, 0.0, -60.0..=24.0, " dB");
        }
    });
    *node != before
}

fn optional_f64(ui: &mut Ui, label: &str, value: &mut Option<f64>, default: f64, range: RangeInclusive<f64>, suffix: &str) {
    ui.horizontal(|ui| {
        let mut on = value.is_some();
        if ui.checkbox(&mut on, label).changed() {
            *value = if on { Some(default) } else { None };
        }
        if let Some(v) = value.as_mut() {
            ui.add(DragValue::new(v).range(range).speed(0.05).suffix(suffix));
        }
    });
}

fn optional_string(ui: &mut Ui, label: &str, value: &mut Option<String>) {
    ui.horizontal(|ui| {
        let mut on = value.is_some();
        if ui.checkbox(&mut on, label).changed() {
            *value = if on { Some(String::new()) } else { None };
        }
        if let Some(text) = value.as_mut() {
            ui.add(TextEdit::singleline(text).desired_width(130.0));
        }
    });
}
