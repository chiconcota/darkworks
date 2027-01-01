//! Chạy và kiểm tra Workflow Graph qua engine (`workflow.runDoc`, `workflow.validate`).

use egui::{Color32, RichText, Ui};
use egui_snarl::NodeId;
use serde_json::{Value, json};

use super::state::WorkflowGraphState;
use crate::FilmcraftApp;

fn set_status(app: &mut FilmcraftApp, state: &mut WorkflowGraphState, message: String) {
    state.status_message = message.clone();
    app.ui.status = message;
}

/// Gửi đồ thị hiện tại lên engine để thực thi trên Timeline (1 bước Undo của engine).
pub fn run_doc(app: &mut FilmcraftApp, state: &mut WorkflowGraphState) {
    let doc_json = match state.doc_json() {
        Ok(value) => value,
        Err(e) => {
            set_status(app, state, format!("✖ Lỗi tạo tài liệu Workflow: {e}"));
            return;
        }
    };
    match app.session.execute("workflow.runDoc", json!({ "doc": doc_json })) {
        Ok(value) => {
            let steps = value["steps"].as_array().map_or(0, Vec::len);
            let ran = value["ran"].as_bool().unwrap_or(false);
            let suffix = if ran { "" } else { " (dry run)" };
            set_status(app, state, format!("✔ Đã chạy workflow: {steps} bước{suffix}"));
            state.last_run = Some(value);
        }
        Err(e) => {
            set_status(app, state, format!("✖ Chạy workflow thất bại: {e}"));
            state.last_run = Some(json!({ "error": e.to_string() }));
        }
    }
}

/// Kiểm tra tính hợp lệ của đồ thị bằng `workflow.validate`.
pub fn validate_doc(app: &mut FilmcraftApp, state: &mut WorkflowGraphState) {
    let doc_json = match state.doc_json() {
        Ok(value) => value,
        Err(e) => {
            set_status(app, state, format!("✖ Lỗi tạo tài liệu Workflow: {e}"));
            return;
        }
    };
    match app.session.execute("workflow.validate", json!({ "doc": doc_json })) {
        Ok(value) => {
            if value["valid"].as_bool().unwrap_or(false) {
                let order: Vec<String> = value["order"]
                    .as_array()
                    .map(|ids| {
                        ids.iter()
                            .filter_map(|id| id.as_u64())
                            .map(|id| {
                                let title = state
                                    .snarl
                                    .get_node(NodeId(id as usize))
                                    .map_or_else(|| format!("node {id}"), |node| node.title().to_string());
                                format!("#{id} {title}")
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                set_status(app, state, format!("✔ Hợp lệ — thứ tự chạy: {}", order.join(" → ")));
            } else {
                let error = value["error"].as_str().unwrap_or("không rõ lỗi");
                set_status(app, state, format!("✖ Không hợp lệ: {error}"));
            }
        }
        Err(e) => set_status(app, state, format!("✖ Kiểm tra thất bại: {e}")),
    }
}

/// Hiển thị kết quả lần chạy gần nhất (từng bước node + kết quả, hoặc lỗi).
pub fn render_result(ui: &mut Ui, state: &WorkflowGraphState) {
    let Some(value) = &state.last_run else { return };
    if let Some(error) = value["error"].as_str() {
        ui.label(RichText::new(format!("✖ {error}")).color(Color32::from_rgb(255, 110, 110)).small());
        return;
    }
    let Some(steps) = value["steps"].as_array() else { return };
    if steps.is_empty() {
        return;
    }
    egui::CollapsingHeader::new(format!("Kết quả lần chạy ({})", steps.len())).default_open(true).show(ui, |ui| {
        egui::ScrollArea::vertical().max_height(110.0).show(ui, |ui| {
            for step in steps {
                let node = step["node"].as_u64().unwrap_or(0);
                let title = step["title"].as_str().unwrap_or("?");
                let result = compact_result(&step["result"]);
                ui.label(RichText::new(format!("• #{node} {title}: {result}")).small());
            }
        });
    });
}

fn compact_result(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => "—".to_string(),
        other => {
            let text = other.to_string();
            if text.chars().count() > 140 {
                format!("{}…", text.chars().take(140).collect::<String>())
            } else {
                text
            }
        }
    }
}
