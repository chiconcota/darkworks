//! Palette thêm node Workflow theo nhóm (Reader / Processor / Writer).

use darkworks_workflow_core::{WorkflowCategory, WorkflowNode};
use egui::{Pos2, RichText, Ui};
use egui_snarl::Snarl;

use super::state::WorkflowGraphState;
use super::viewer::WorkflowViewer;

const CATEGORIES: [(WorkflowCategory, &str); 3] = [
    (WorkflowCategory::Reader, "📥 Reader"),
    (WorkflowCategory::Processor, "⚙ Processor"),
    (WorkflowCategory::Writer, "💾 Writer"),
];

/// Menu thêm node trong context menu chuột phải trên canvas Snarl.
pub fn graph_menu(ui: &mut Ui, snarl: &mut Snarl<WorkflowNode>, viewer: &mut WorkflowViewer, pos: Pos2) {
    ui.label(RichText::new("➕ Thêm Node").strong());
    ui.separator();
    for (category, label) in CATEGORIES {
        ui.menu_button(label, |ui| {
            for node in WorkflowNode::palette().into_iter().filter(|node| node.category() == category) {
                if ui.button(node.title()).on_hover_text(node.summary()).clicked() {
                    viewer.push_snapshot(snarl);
                    snarl.insert_node(pos, node);
                    ui.close();
                }
            }
        });
    }
}

/// Menu "➕ Add Node" trên thanh công cụ của panel.
pub fn toolbar_add_node_menu(ui: &mut Ui, state: &mut WorkflowGraphState) {
    let pos = state.next_insert_pos();
    ui.menu_button("➕ Add Node", |ui| {
        for (category, label) in CATEGORIES {
            ui.menu_button(label, |ui| {
                for node in WorkflowNode::palette().into_iter().filter(|node| node.category() == category) {
                    let title = node.title();
                    if ui.button(title).on_hover_text(node.summary()).clicked() {
                        state.insert_node(node, pos);
                        state.status_message = format!("Đã thêm node '{title}'");
                        ui.close();
                    }
                }
            });
        }
    });
}
