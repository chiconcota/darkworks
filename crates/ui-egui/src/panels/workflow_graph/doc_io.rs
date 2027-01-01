//! Thanh công cụ và thao tác Lưu / Nạp / Xóa / Undo / Redo cho Workflow Graph.

use darkworks_workflow_core::WorkflowPreset;
use egui::{Color32, RichText, Ui};
use serde_json::json;

use super::state::{self, WorkflowGraphState, WorkflowListItem, ZoomAction};
use super::{palette, run};
use crate::FilmcraftApp;

/// Thanh công cụ phía trên của panel Workflow Graph.
pub fn toolbar(app: &mut FilmcraftApp, ui: &mut Ui, state: &mut WorkflowGraphState) {
    let ctx = ui.ctx().clone();
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("⚙ Workflow Graph").strong().color(Color32::from_rgb(255, 190, 80)));
        ui.separator();

        if ui
            .button(RichText::new("▶ RUN WORKFLOW").strong())
            .on_hover_text("Chạy workflow lên Timeline (1 bước Undo của engine)")
            .clicked()
        {
            run::run_doc(app, state);
        }
        if ui.button("✔ Validate").on_hover_text("Kiểm tra đồ thị và thứ tự chạy").clicked() {
            run::validate_doc(app, state);
        }

        ui.separator();
        palette::toolbar_add_node_menu(ui, state);

        ui.separator();
        ui.label("Tên:");
        ui.add(egui::TextEdit::singleline(&mut state.preset_name).desired_width(150.0).hint_text("Tên workflow"));
        if ui.button("💾 Save").on_hover_text("Lưu vào thư viện Workflows").clicked() {
            save_current(app, &ctx, state);
        }

        let load_resp = ui.button("📂 Load");
        if load_resp.clicked() {
            state::refresh_list(app, &ctx, state);
        }
        egui::Popup::menu(&load_resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            load_menu(app, &ctx, ui, state);
        });

        if ui.button("Clear").on_hover_text("Xóa toàn bộ đồ thị hiện tại").clicked() {
            state.clear_doc();
        }

        let can_undo = !state.undo_stack.is_empty();
        let can_redo = !state.redo_stack.is_empty();
        if ui.add_enabled(can_undo, egui::Button::new("↶ Undo")).on_hover_text("Hoàn tác thao tác cục bộ [Ctrl+Z]").clicked()
            && state.undo()
        {
            state.status_message = "Đã hoàn tác (Undo)".to_string();
        }
        if ui.add_enabled(can_redo, egui::Button::new("↷ Redo")).on_hover_text("Làm lại thao tác [Ctrl+Y]").clicked()
            && state.redo()
        {
            state.status_message = "Đã làm lại (Redo)".to_string();
        }

        ui.separator();
        if ui.button(RichText::new("🔍 -").strong()).on_hover_text("Thu nhỏ (Zoom Out 80%)").clicked() {
            state.zoom_action = Some(ZoomAction::ZoomOut);
        }
        let zoom_pct = (state.current_zoom * 100.0).round() as i32;
        if ui.button(format!("{zoom_pct}%")).on_hover_text("Khôi phục tỷ lệ 100%").clicked() {
            state.zoom_action = Some(ZoomAction::Reset100);
        }
        if ui.button(RichText::new("🔍 +").strong()).on_hover_text("Phóng to (Zoom In 125%)").clicked() {
            state.zoom_action = Some(ZoomAction::ZoomIn);
        }
        if ui.button("🎯 Fit View").on_hover_text("Căn giữa toàn bộ Node").clicked() {
            state.zoom_action = Some(ZoomAction::FitAll);
        }
    });
}

/// Lưu đồ thị hiện tại vào thư viện Workflows (`workflow.save`).
pub fn save_current(app: &mut FilmcraftApp, ctx: &egui::Context, state: &mut WorkflowGraphState) {
    let name = state.preset_name.trim().to_string();
    if name.is_empty() {
        state.status_message = "✖ Hãy nhập tên workflow trước khi lưu".to_string();
        return;
    }
    let doc_json = match state.doc_json() {
        Ok(value) => value,
        Err(e) => {
            state.status_message = format!("✖ Lỗi tạo tài liệu Workflow: {e}");
            return;
        }
    };
    let mut params = json!({ "name": name, "doc": doc_json });
    if !state.preset_id.trim().is_empty() {
        params["id"] = json!(state.preset_id.trim());
    }
    if !state.preset_description.trim().is_empty() {
        params["description"] = json!(state.preset_description.trim());
    }
    match app.session.execute("workflow.save", params) {
        Ok(value) => {
            if let Some(id) = value["id"].as_str().filter(|id| !id.is_empty()) {
                state.preset_id = id.to_string();
            }
            let path = value["path"].as_str().unwrap_or("");
            state.status_message = format!("✔ Đã lưu workflow '{name}' → {path}");
            app.ui.status = state.status_message.clone();
            state::refresh_list(app, ctx, state);
        }
        Err(e) => {
            state.status_message = format!("✖ Lưu workflow thất bại: {e}");
            app.ui.status = state.status_message.clone();
        }
    }
}

/// Nạp workflow theo id (`workflow.load`) vào đồ thị.
pub fn load_by_id(app: &mut FilmcraftApp, state: &mut WorkflowGraphState, id: &str) -> bool {
    match app.session.execute("workflow.load", json!({ "id": id })) {
        Ok(value) => {
            let preset_value = &value["preset"];
            match WorkflowPreset::from_json(&preset_value.to_string()) {
                Ok(preset) => {
                    let count = preset.doc.nodes.len();
                    state.load_preset(&preset);
                    state.status_message = format!("✔ Đã nạp workflow '{}' ({count} node)", preset.name);
                    app.ui.status = state.status_message.clone();
                    true
                }
                Err(e) => {
                    state.status_message = format!("✖ Workflow không hợp lệ: {e}");
                    false
                }
            }
        }
        Err(e) => {
            state.status_message = format!("✖ Không nạp được workflow: {e}");
            app.ui.status = state.status_message.clone();
            false
        }
    }
}

/// Xóa một workflow user (`workflow.delete`).
fn delete_by_id(app: &mut FilmcraftApp, ctx: &egui::Context, state: &mut WorkflowGraphState, id: &str) {
    match app.session.execute("workflow.delete", json!({ "id": id })) {
        Ok(value) => {
            let deleted = value["deleted"].as_bool().unwrap_or(false);
            state.status_message = if deleted {
                format!("✔ Đã xóa workflow '{id}'")
            } else {
                format!("✖ Không xóa được workflow '{id}' (builtin?)")
            };
            state::refresh_list(app, ctx, state);
        }
        Err(e) => state.status_message = format!("✖ Xóa workflow thất bại: {e}"),
    }
}

/// Nội dung popup "📂 Load".
fn load_menu(app: &mut FilmcraftApp, ctx: &egui::Context, ui: &mut Ui, state: &mut WorkflowGraphState) {
    let all: Vec<WorkflowListItem> = state.workflows.clone();
    let builtin: Vec<WorkflowListItem> = all.iter().filter(|item| item.builtin).cloned().collect();
    let user: Vec<WorkflowListItem> = all.iter().filter(|item| !item.builtin).cloned().collect();
    if all.is_empty() {
        ui.label(RichText::new("Chưa có workflow nào trong thư viện").weak());
    }
    if !builtin.is_empty() {
        ui.label(RichText::new("Builtin").weak().small());
        for item in &builtin {
            if item_button(ui, item).clicked() {
                load_by_id(app, state, &item.id);
                ui.close();
            }
        }
    }
    if !user.is_empty() {
        ui.separator();
        ui.label(RichText::new("Của bạn").weak().small());
        for item in &user {
            ui.horizontal(|ui| {
                if item_button(ui, item).clicked() {
                    load_by_id(app, state, &item.id);
                    ui.close();
                }
                if ui.button("🗑").on_hover_text("Xóa workflow này khỏi thư viện").clicked() {
                    delete_by_id(app, ctx, state, &item.id);
                }
            });
        }
    }
    ui.separator();
    if ui.button("➕ Đồ thị trống mới").clicked() {
        state.clear_doc();
        ui.close();
    }
}

fn item_button(ui: &mut Ui, item: &WorkflowListItem) -> egui::Response {
    ui.button(format!("{} ({} node)", item.name, item.nodes))
        .on_hover_text(format!("{}\nid: {}", item.description, item.id))
}
