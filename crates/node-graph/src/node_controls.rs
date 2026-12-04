//! Bộ điều phối UI Controls theo mô hình `1 File Main + 1 Folder Theo Nhóm` (`node_controls/`).

mod blur_distort;
mod color_keyer;
mod generators;
mod transform_crop_blend;
mod transition;

use egui::{Color32, CursorIcon, DragValue, Pos2, Response, Stroke, TextEdit, Ui, vec2};
use egui_snarl::NodeId;

use crate::node::DarkNode;

#[inline]
pub fn drag_val(ui: &mut Ui, dv: DragValue<'_>) -> Response {
    let r = ui.add(dv);
    if r.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
    }
    r
}

#[inline]
pub fn text_edit(ui: &mut Ui, text: &mut String) -> Response {
    let r = ui.add(TextEdit::singleline(text).desired_width(175.0));
    if r.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::Text);
    }
    r
}

#[inline]
pub fn text_edit_multi(ui: &mut Ui, text: &mut String) -> Response {
    let r = ui.add(TextEdit::multiline(text).desired_width(180.0).desired_rows(2));
    if r.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::Text);
    }
    r
}

#[inline]
pub fn check_box(ui: &mut Ui, checked: &mut bool, text: &str) -> Response {
    let r = ui.checkbox(checked, text);
    if r.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    r
}

#[inline]
pub fn btn(ui: &mut Ui, text: &str) -> Response {
    let r = ui.button(text);
    if r.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    r
}

/// Yêu cầu kích hoạt Eyedropper phát sinh từ nút bấm trên Node UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeEyedropperRequest {
    pub node_id: NodeId,
    pub param: &'static str,
}

/// Trạng thái Eyedropper đang bật để tô sáng nút ống hút trên Node UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeEyedropperActive {
    pub node_id: NodeId,
    pub param: String,
}

#[must_use]
pub fn eyedropper_request_id() -> egui::Id {
    egui::Id::unique("darkworks-node-eyedropper-req")
}

#[must_use]
pub fn eyedropper_active_id() -> egui::Id {
    egui::Id::unique("darkworks-node-eyedropper-active")
}

fn draw_eyedropper_btn(ui: &mut Ui, node_id: NodeId, param: &'static str) {
    let active = ui
        .ctx()
        .data(|d| d.get_temp::<NodeEyedropperActive>(eyedropper_active_id()))
        .is_some_and(|a| a.node_id == node_id && a.param == param);
    let (rect, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let bg = if active {
            Color32::from_rgb(0, 165, 220)
        } else if resp.hovered() {
            Color32::from_gray(72)
        } else {
            Color32::from_gray(46)
        };
        p.rect_filled(rect, 3.0, bg);
        let fg = if active { Color32::BLACK } else { Color32::from_gray(230) };
        let c = rect.center();
        p.line_segment([c + vec2(-4.5, 4.5), c + vec2(1.5, -1.5)], Stroke::new(1.6, fg));
        p.line_segment([c + vec2(0.0, -3.0), c + vec2(3.0, 0.0)], Stroke::new(1.4, fg));
        p.line_segment([c + vec2(1.5, -1.5), c + vec2(4.2, -4.2)], Stroke::new(2.2, fg));
        p.circle_filled(Pos2::new(c.x - 4.8, c.y + 4.8), 1.0, fg);
    }
    let resp = resp.on_hover_text("Hút màu từ Program Monitor (Esc hủy)");
    if resp.clicked() {
        ui.ctx().data_mut(|d| {
            d.insert_temp(eyedropper_request_id(), NodeEyedropperRequest { node_id, param });
        });
    }
}

pub(crate) fn color_picker_rgba_ex(
    ui: &mut Ui,
    node_id: NodeId,
    param: &'static str,
    color: &mut [f32; 4],
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let r = ui.color_edit_button_rgba_unmultiplied(color);
        if r.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        draw_eyedropper_btn(ui, node_id, param);
    });
}

pub(crate) fn color_picker_rgb_ex(
    ui: &mut Ui,
    node_id: NodeId,
    param: &'static str,
    color: &mut [f32; 3],
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let r = ui.color_edit_button_rgb(color);
        if r.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        draw_eyedropper_btn(ui, node_id, param);
    });
}

/// Render toàn bộ thông số của các Atomic Nodes theo chiều dọc gọn gàng.
pub fn render_node_body(node: &mut DarkNode, ui: &mut Ui) {
    render_node_body_for(NodeId(0), node, ui);
}

/// Render toàn bộ thông số của Node kèm `NodeId` để gắn Eyedropper theo từng node/tham số.
pub fn render_node_body_for(node_id: NodeId, node: &mut DarkNode, ui: &mut Ui) {
    let node_ptr = std::ptr::from_ref(node) as usize;
    ui.vertical(|ui| {
        ui.set_max_width(210.0);
        let _handled = generators::render(node_id, node, node_ptr, ui)
            || color_keyer::render(node_id, node, node_ptr, ui)
            || blur_distort::render(node_id, node, node_ptr, ui)
            || transform_crop_blend::render(node, node_ptr, ui)
            || transition::render(node_id, node, node_ptr, ui);
    });
}
