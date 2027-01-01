//! Panel **Workflow / Automation Graph** của Darkworks.
//!
//! Đồ thị DAG tác động lên Timeline (cắt / thêm / sửa / xóa clip), hoàn toàn tách biệt khỏi
//! Effect Node Graph: dùng `Snarl<WorkflowNode>` riêng, `WorkflowViewer` riêng và
//! `darkworks-workflow-core` làm mô hình dữ liệu.
//!
//! - `state`: trạng thái panel + chuyển đổi Snarl ↔ `WorkflowDoc` + lịch sử Undo/Redo cục bộ.
//! - `viewer`: vẽ node / pin / dây nối.
//! - `controls`: control tham số cho từng loại node.
//! - `palette`: menu thêm node theo nhóm.
//! - `doc_io`: toolbar và thao tác Save / Load / Clear.
//! - `run`: chạy / kiểm tra workflow qua engine.

pub mod controls;
pub mod doc_io;
pub mod palette;
pub mod run;
pub mod state;
pub mod viewer;

use egui::{Align2, Color32, FontId, Rect, RichText, Ui};
use egui_snarl::ui::{BackgroundPattern, Grid, SnarlStyle};

use crate::FilmcraftApp;
use state::WorkflowGraphState;

const SNARL_CANVAS_ID: &str = "darkworks-workflow-snarl-canvas";

/// Hiển thị panel Workflow Graph trong dock của Darkworks.
pub fn show(app: &mut FilmcraftApp, ui: &mut Ui, rect: Rect) {
    if ui.rect_contains_pointer(rect) && ui.input(|i| i.pointer.any_pressed() || i.pointer.any_down()) {
        app.ui.focused = crate::dock::PanelKind::WorkflowGraph;
    }
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    let ui = &mut child;

    let state_arc = state::get_or_init_state(ui.ctx());
    let Ok(mut state_guard) = state_arc.lock() else {
        ui.label("Lỗi khóa bộ nhớ Workflow Graph");
        return;
    };
    let state = &mut *state_guard;

    if !state.workflows_loaded {
        state::refresh_list(app, ui.ctx(), state);
    }

    doc_io::toolbar(app, ui, state);

    if !state.status_message.is_empty() {
        ui.horizontal(|ui| {
            ui.label(RichText::new("ℹ ").color(Color32::from_rgb(255, 190, 80)).small());
            ui.label(RichText::new(&state.status_message).weak().small());
        });
    }
    run::render_result(ui, state);
    ui.separator();

    if !state.loaded {
        empty_state(app, ui, state);
        return;
    }
    canvas(ui, state);
}

/// Màn hình hướng dẫn khi chưa nạp đồ thị nào: nối node rồi chạy, hoặc nạp workflow mẫu.
fn empty_state(app: &mut FilmcraftApp, ui: &mut Ui, state: &mut WorkflowGraphState) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(16.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("⚙ Workflow / Automation Graph").heading());
            ui.add_space(6.0);
            ui.label("Nối Timeline Source → … → Writer rồi bấm ▶ RUN WORKFLOW để áp dụng thay đổi lên Timeline.");
            ui.label(RichText::new("Đồ thị tác động Timeline (cắt / thêm / sửa clip), tách biệt với Effect Node Graph.").weak().small());
        });
        ui.add_space(12.0);
        ui.separator();
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Nạp workflow có sẵn:").strong());
        });
        ui.add_space(8.0);
        let items = state.workflows.clone();
        if items.is_empty() {
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Chưa có workflow nào — bấm ➕ Add Node để tự tạo đồ thị.").weak());
            });
        }
        ui.horizontal_wrapped(|ui| {
            ui.add_space(12.0);
            for item in &items {
                let label = if item.builtin { format!("📥 {}", item.name) } else { format!("👤 {}", item.name) };
                let resp = ui
                    .button(label)
                    .on_hover_text(format!("{}\n{} node · id: {}", item.description, item.nodes, item.id));
                if resp.clicked() {
                    doc_io::load_by_id(app, state, &item.id);
                }
            }
        });
        ui.add_space(12.0);
        ui.vertical_centered(|ui| {
            if ui.button("➕ Bắt đầu đồ thị trống").clicked() {
                state.clear_doc();
            }
        });
    });
}

/// Canvas Snarl hiển thị đồ thị Workflow.
fn canvas(ui: &mut Ui, state: &mut WorkflowGraphState) {
    let snarl_id = egui::Id::unique(SNARL_CANVAS_ID);
    let mut style = SnarlStyle::new();
    style.bg_pattern = Some(BackgroundPattern::Grid(Grid::new(egui::vec2(20.0, 20.0), 0.0)));
    style.centering = Some(true);

    let canvas_rect = ui.available_rect_before_wrap();
    let mut canvas_ui = ui.new_child(egui::UiBuilder::new().max_rect(canvas_rect));

    let mut workflow_viewer = viewer::WorkflowViewer::new(
        state.zoom_action.take(),
        state.current_zoom,
        state.current_to_global,
        state.titles.clone(),
    );
    egui_snarl::ui::SnarlWidget::new()
        .id(snarl_id)
        .style(style)
        .show(&mut state.snarl, &mut workflow_viewer, &mut canvas_ui);

    state.current_to_global = workflow_viewer.to_global;
    state.current_zoom = workflow_viewer.current_scale;
    state.titles = workflow_viewer.titles;
    if let Some(removed) = workflow_viewer.node_to_remove {
        state.snarl.remove_node(removed);
        state.titles.remove(&removed);
        egui_snarl::ui::deselect_all_nodes(snarl_id, ui.ctx());
    }
    if !workflow_viewer.undo.is_empty() {
        state.push_viewer_undos(workflow_viewer.undo.drain(..));
    }

    handle_shortcuts(ui, snarl_id, state);

    if state.snarl.node_ids().next().is_none() {
        ui.painter().text(
            canvas_rect.center(),
            Align2::CENTER_CENTER,
            "Đồ thị trống — bấm ➕ Add Node hoặc chuột phải lên canvas để thêm node",
            FontId::proportional(13.0),
            Color32::from_gray(150),
        );
    }
}

/// Phím tắt: Delete/Backspace xóa node đang chọn, Ctrl+Z / Ctrl+Shift+Z hoàn tác / làm lại.
fn handle_shortcuts(ui: &mut Ui, snarl_id: egui::Id, state: &mut WorkflowGraphState) {
    if ui.ctx().egui_wants_keyboard_input() {
        return;
    }
    let delete_key = ui.input_mut(|i| {
        i.consume_key(egui::Modifiers::NONE, egui::Key::Delete) || i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace)
    });
    if delete_key {
        let selected = egui_snarl::ui::get_selected_nodes(snarl_id, ui.ctx());
        if !selected.is_empty() {
            state.push_undo();
            let count = selected.len();
            for node_id in selected {
                state.snarl.remove_node(node_id);
                state.titles.remove(&node_id);
            }
            egui_snarl::ui::deselect_all_nodes(snarl_id, ui.ctx());
            state.status_message = format!("Đã xóa {count} node được chọn");
        }
    }
    let undo_key = ui.input_mut(|i| {
        i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z) || i.consume_key(egui::Modifiers::CTRL, egui::Key::Z)
    });
    let redo_key = ui.input_mut(|i| {
        i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Z)
            || i.consume_key(egui::Modifiers::CTRL | egui::Modifiers::SHIFT, egui::Key::Z)
            || i.consume_key(egui::Modifiers::COMMAND, egui::Key::Y)
            || i.consume_key(egui::Modifiers::CTRL, egui::Key::Y)
    });
    if undo_key {
        if state.undo() {
            state.status_message = "Đã hoàn tác (Undo: Ctrl+Z)".to_string();
        }
    } else if redo_key && state.redo() {
        state.status_message = "Đã làm lại (Redo: Ctrl+Y)".to_string();
    }
}
