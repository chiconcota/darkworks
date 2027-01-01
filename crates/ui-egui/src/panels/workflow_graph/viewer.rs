//! Trình kết xuất `SnarlViewer` cho Workflow Graph (không dùng chung với Effect Node Graph).

use std::collections::HashMap;

use darkworks_workflow_core::{WorkflowCategory, WorkflowNode};
use egui::{Color32, CursorIcon, Pos2, Rect, RichText, Ui, Vec2, vec2};
use egui_snarl::{
    InPin, NodeId, OutPin, Snarl,
    ui::{PinInfo, SnarlViewer},
};

use super::controls;
use super::palette;
use super::state::{WorkflowSnapshot, ZoomAction};

/// Màu header node theo nhóm.
pub fn category_color(category: WorkflowCategory) -> Color32 {
    match category {
        WorkflowCategory::Reader => Color32::from_rgb(32, 96, 140),
        WorkflowCategory::Processor => Color32::from_rgb(120, 70, 150),
        WorkflowCategory::Writer => Color32::from_rgb(36, 120, 84),
    }
}

/// Màu pin theo kiểu Socket.
pub fn socket_color(ty: darkworks_workflow_core::WorkflowSocketType) -> Color32 {
    let [r, g, b] = ty.color_rgb();
    Color32::from_rgb(r, g, b)
}

/// Viewer điều khiển cách vẽ và tương tác với các node của Workflow Graph.
pub struct WorkflowViewer {
    pub zoom_action: Option<ZoomAction>,
    pub current_scale: f32,
    pub to_global: egui::emath::TSTransform,
    pub prev_translation: Vec2,
    pub titles: HashMap<NodeId, Option<String>>,
    pub node_to_remove: Option<NodeId>,
    /// Các ảnh chụp (trạng thái TRƯỚC mỗi thao tác) thu được trong frame này.
    pub undo: Vec<WorkflowSnapshot>,
}

impl WorkflowViewer {
    pub fn new(
        zoom_action: Option<ZoomAction>,
        current_scale: f32,
        to_global: egui::emath::TSTransform,
        titles: HashMap<NodeId, Option<String>>,
    ) -> Self {
        Self { zoom_action, current_scale, to_global, prev_translation: to_global.translation, titles, node_to_remove: None, undo: Vec::new() }
    }

    /// Đẩy ảnh chụp hiện tại của snarl vào danh sách Undo của frame.
    pub fn push_snapshot(&mut self, snarl: &Snarl<WorkflowNode>) {
        self.undo.push(WorkflowSnapshot { snarl: snarl.clone(), titles: self.titles.clone() });
    }

    fn snapshot_with_replaced(snarl: &Snarl<WorkflowNode>, node: NodeId, old: WorkflowNode, titles: &HashMap<NodeId, Option<String>>) -> WorkflowSnapshot {
        let mut snap = snarl.clone();
        snap[node] = old;
        WorkflowSnapshot { snarl: snap, titles: titles.clone() }
    }
}

#[allow(refining_impl_trait)]
impl SnarlViewer<WorkflowNode> for WorkflowViewer {
    fn title(&mut self, node: &WorkflowNode) -> String {
        node.title().to_string()
    }

    fn header_frame(
        &mut self,
        default: egui::Frame,
        node: NodeId,
        _inputs: &[InPin],
        _outputs: &[OutPin],
        snarl: &Snarl<WorkflowNode>,
    ) -> egui::Frame {
        let category = snarl.get_node(node).map_or(WorkflowCategory::Writer, WorkflowNode::category);
        default.fill(category_color(category))
    }

    fn has_node_menu(&mut self, _node: &WorkflowNode) -> bool {
        true
    }

    fn show_node_menu(&mut self, node: NodeId, inputs: &[InPin], outputs: &[OutPin], ui: &mut Ui, snarl: &mut Snarl<WorkflowNode>) {
        let title = snarl.get_node(node).map_or("Node", WorkflowNode::title);
        ui.label(RichText::new(title).strong());
        ui.separator();
        if !inputs.is_empty() && ui.button("✂ Ngắt dây In").clicked() {
            let has_wire = inputs.iter().any(|pin| snarl.wires().any(|(_, in_pin)| in_pin == pin.id));
            if has_wire {
                self.push_snapshot(snarl);
                for pin in inputs {
                    snarl.drop_inputs(pin.id);
                }
            }
            ui.close();
        }
        if !outputs.is_empty() && ui.button("✂ Ngắt dây Out").clicked() {
            let has_wire = outputs.iter().any(|pin| snarl.wires().any(|(out_pin, _)| out_pin == pin.id));
            if has_wire {
                self.push_snapshot(snarl);
                for pin in outputs {
                    snarl.drop_outputs(pin.id);
                }
            }
            ui.close();
        }
        ui.separator();
        if ui.button(RichText::new("🗑 Xóa Node (Delete)").color(Color32::from_rgb(255, 100, 100))).clicked() {
            self.push_snapshot(snarl);
            self.node_to_remove = Some(node);
            ui.close();
        }
    }

    fn has_graph_menu(&mut self, _pos: Pos2, _snarl: &mut Snarl<WorkflowNode>) -> bool {
        true
    }

    fn show_graph_menu(&mut self, pos: Pos2, ui: &mut Ui, snarl: &mut Snarl<WorkflowNode>) {
        palette::graph_menu(ui, snarl, self, pos);
    }

    fn show_header(&mut self, node: NodeId, _inputs: &[InPin], _outputs: &[OutPin], ui: &mut Ui, snarl: &mut Snarl<WorkflowNode>) {
        let default_title = snarl.get_node(node).map_or("Node", WorkflowNode::title);
        let custom = self.titles.get(&node).and_then(|t| t.as_deref()).filter(|t| !t.is_empty());
        let display = match custom {
            Some(custom) => format!("{custom} ({default_title})"),
            None => default_title.to_string(),
        };
        ui.horizontal(|ui| {
            let resp = ui.label(RichText::new(display).strong());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let del = ui
                    .add(egui::Button::new(RichText::new("✖").color(Color32::from_rgb(255, 110, 110)).small()).frame(false))
                    .on_hover_text("Xóa Node");
                if del.clicked() {
                    self.push_snapshot(snarl);
                    self.node_to_remove = Some(node);
                }
            });
        });
    }

    fn current_transform(&mut self, to_global: &mut egui::emath::TSTransform, snarl: &mut Snarl<WorkflowNode>) {
        self.prev_translation = to_global.translation;
        self.to_global = *to_global;
        self.current_scale = to_global.scaling;
        let Some(action) = self.zoom_action.take() else { return };
        match action {
            ZoomAction::ZoomIn => to_global.scaling = (to_global.scaling * 1.25).clamp(0.1, 5.0),
            ZoomAction::ZoomOut => to_global.scaling = (to_global.scaling * 0.8).clamp(0.1, 5.0),
            ZoomAction::Reset100 => to_global.scaling = 1.0,
            ZoomAction::FitAll => {
                let mut bounds = Rect::NOTHING;
                for (id, _) in snarl.node_ids() {
                    if let Some(info) = snarl.get_node_info(id) {
                        bounds.extend_with(info.pos);
                    }
                }
                if bounds.is_finite() {
                    to_global.scaling = 1.0;
                    to_global.translation = -bounds.center().to_vec2() + vec2(400.0, 300.0);
                }
            }
        }
        self.to_global = *to_global;
        self.current_scale = to_global.scaling;
    }

    fn inputs(&mut self, node: &WorkflowNode) -> usize {
        node.inputs().len()
    }

    fn outputs(&mut self, node: &WorkflowNode) -> usize {
        node.outputs().len()
    }

    fn show_input(&mut self, pin: &InPin, ui: &mut Ui, snarl: &mut Snarl<WorkflowNode>) -> PinInfo {
        let Some((name, ty, optional)) = snarl
            .get_node(pin.id.node)
            .and_then(|node| node.inputs().get(pin.id.input))
            .map(|def| (def.name, def.ty, def.optional))
        else {
            return PinInfo::circle();
        };
        let label = if optional { format!("{name} (tùy chọn)") } else { name.to_string() };
        ui.label(RichText::new(label).small());
        PinInfo::circle().with_fill(socket_color(ty))
    }

    fn show_output(&mut self, pin: &OutPin, ui: &mut Ui, snarl: &mut Snarl<WorkflowNode>) -> PinInfo {
        let Some((name, ty)) = snarl
            .get_node(pin.id.node)
            .and_then(|node| node.outputs().get(pin.id.output))
            .map(|def| (def.name, def.ty))
        else {
            return PinInfo::circle();
        };
        ui.add_space(10.0);
        ui.label(RichText::new(name).small());
        let color = socket_color(ty);
        PinInfo::circle().with_fill(color).with_wire_color(color)
    }

    fn has_body(&mut self, _node: &WorkflowNode) -> bool {
        true
    }

    fn show_body(&mut self, node_id: NodeId, _inputs: &[InPin], _outputs: &[OutPin], ui: &mut Ui, snarl: &mut Snarl<WorkflowNode>) {
        let Some(old) = snarl.get_node(node_id).cloned() else { return };
        let summary = old.summary();
        let mut node = old.clone();
        let changed = ui
            .push_id(("wf-node-body", node_id.0), |ui| {
                ui.label(RichText::new(summary).weak().small());
                controls::show(node_id, &mut node, ui)
            })
            .inner;
        if changed {
            self.undo.push(Self::snapshot_with_replaced(snarl, node_id, old, &self.titles));
            snarl[node_id] = node;
        }
    }

    fn connect(&mut self, from: &OutPin, to: &InPin, snarl: &mut Snarl<WorkflowNode>) {
        if from.id.node == to.id.node {
            return;
        }
        let Some(out_ty) = snarl.get_node(from.id.node).and_then(|node| node.outputs().get(from.id.output)).map(|pin| pin.ty) else {
            return;
        };
        let Some(in_ty) = snarl.get_node(to.id.node).and_then(|node| node.inputs().get(to.id.input)).map(|pin| pin.ty) else {
            return;
        };
        if out_ty != in_ty {
            return;
        }
        if snarl.wires().any(|(out_pin, in_pin)| out_pin == from.id && in_pin == to.id) {
            return;
        }
        self.push_snapshot(snarl);
        if snarl.wires().any(|(_, in_pin)| in_pin == to.id) {
            snarl.drop_inputs(to.id);
        }
        snarl.connect(from.id, to.id);
    }

    fn disconnect(&mut self, from: &OutPin, to: &InPin, snarl: &mut Snarl<WorkflowNode>) {
        if snarl.wires().any(|(out_pin, in_pin)| out_pin == from.id && in_pin == to.id) {
            self.push_snapshot(snarl);
            snarl.disconnect(from.id, to.id);
        }
    }

    fn drop_inputs(&mut self, pin: &InPin, snarl: &mut Snarl<WorkflowNode>) {
        if snarl.wires().any(|(_, in_pin)| in_pin == pin.id) {
            self.push_snapshot(snarl);
            snarl.drop_inputs(pin.id);
        }
    }

    fn drop_outputs(&mut self, pin: &OutPin, snarl: &mut Snarl<WorkflowNode>) {
        if snarl.wires().any(|(out_pin, _)| out_pin == pin.id) {
            self.push_snapshot(snarl);
            snarl.drop_outputs(pin.id);
        }
    }
}
