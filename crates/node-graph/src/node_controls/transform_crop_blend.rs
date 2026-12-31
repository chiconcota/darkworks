//! Bộ điều khiển UI cho nhóm `Transform2D`, `CropMask` (`RoundedCrop`, `AlphaAdjust`) và `Blend`.

use egui::{Color32, ComboBox, DragValue, Grid, Ui};

use crate::node::{BlendMode, DarkNode};
use darkworks_node_graph_core::canvas::{CanvasScene, CanvasShape, CanvasText, CanvasTextAlign};
use crate::node_controls::{check_box, drag_val};

pub(super) fn render(node: &mut DarkNode, node_ptr: usize, ui: &mut Ui) -> bool {
    match node {
        DarkNode::Transform2D {
            position,
            scale,
            rotation_deg,
            anchor,
            opacity,
            flip_h,
            flip_v,
            uniform_scale,
            skew,
            skew_axis,
        } => {
            Grid::new(("xf_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Pos X / Y:");
                ui.horizontal(|ui| {
                    drag_val(ui, DragValue::new(&mut position[0]));
                    drag_val(ui, DragValue::new(&mut position[1]));
                });
                ui.end_row();
                if *uniform_scale {
                    ui.label("Scale:");
                    if drag_val(ui, DragValue::new(&mut scale[0]).speed(0.01)).changed() {
                        scale[1] = scale[0];
                    }
                } else {
                    ui.label("Scale X/Y:");
                    ui.horizontal(|ui| {
                        drag_val(ui, DragValue::new(&mut scale[0]).speed(0.01));
                        drag_val(ui, DragValue::new(&mut scale[1]).speed(0.01));
                    });
                }
                ui.end_row();
                ui.label("Uniform:");
                if check_box(ui, uniform_scale, "Lock X = Y").changed() && *uniform_scale {
                    scale[1] = scale[0];
                }
                ui.end_row();
                ui.label("Rotation:");
                drag_val(ui, DragValue::new(rotation_deg).suffix("°"));
                ui.end_row();
                ui.label("Skew/Axis:");
                ui.horizontal(|ui| {
                    drag_val(ui, DragValue::new(skew).range(-70.0..=70.0).speed(0.2).suffix("°"));
                    drag_val(ui, DragValue::new(skew_axis).range(-360.0..=360.0).speed(0.5).suffix("°"));
                });
                ui.end_row();
                ui.label("Anchor:");
                ui.horizontal(|ui| {
                    drag_val(ui, DragValue::new(&mut anchor[0]).speed(0.01));
                    drag_val(ui, DragValue::new(&mut anchor[1]).speed(0.01));
                });
                ui.end_row();
                ui.label("Opacity:");
                drag_val(ui, DragValue::new(opacity).range(0.0..=1.0).speed(0.01));
                ui.end_row();
            });
            ui.horizontal(|ui| {
                check_box(ui, flip_h, "Flip H");
                check_box(ui, flip_v, "Flip V");
            });
            true
        }
        DarkNode::CropMask {
            top,
            bottom,
            left,
            right,
            feather,
            corner_radius,
            alpha_opacity,
            invert_alpha,
            mask_only,
        } => {
            Grid::new(("cr_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Top:");
                drag_val(ui, DragValue::new(top).range(0.0..=1.0).speed(0.01));
                ui.end_row();
                ui.label("Bottom:");
                drag_val(ui, DragValue::new(bottom).range(0.0..=1.0).speed(0.01));
                ui.end_row();
                ui.label("Left:");
                drag_val(ui, DragValue::new(left).range(0.0..=1.0).speed(0.01));
                ui.end_row();
                ui.label("Right:");
                drag_val(ui, DragValue::new(right).range(0.0..=1.0).speed(0.01));
                ui.end_row();
                ui.label("Feather:");
                drag_val(ui, DragValue::new(feather).range(0.0..=200.0).speed(0.5));
                ui.end_row();
                ui.label("Corner:");
                drag_val(ui, DragValue::new(corner_radius).range(0.0..=500.0).speed(1.0));
                ui.end_row();
                ui.label("Alpha Op:");
                drag_val(ui, DragValue::new(alpha_opacity).range(0.0..=1.0).speed(0.01));
                ui.end_row();
            });
            ui.horizontal(|ui| {
                check_box(ui, invert_alpha, "Invert Alpha");
                check_box(ui, mask_only, "Mask Only");
            });
            true
        }
        DarkNode::PenMask { points, feather, opacity, invert, closed } => {
            Grid::new(("pm_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Points:");
                ui.label(points.len().to_string());
                ui.end_row();
                ui.label("Feather:");
                drag_val(ui, DragValue::new(feather).range(0.0..=200.0).speed(0.5));
                ui.end_row();
                ui.label("Opacity:");
                drag_val(ui, DragValue::new(opacity).range(0.0..=1.0).speed(0.01));
                ui.end_row();
            });
            ui.horizontal(|ui| {
                check_box(ui, invert, "Invert");
                check_box(ui, closed, "Closed");
                if ui.button("+ Point").clicked() {
                    points.push([0.5, 0.5]);
                }
                if ui.button("− Point").clicked() && points.len() > 3 {
                    points.pop();
                }
            });
            true
        }
        DarkNode::Canvas2D { scene } => {
            canvas_controls(scene, node_ptr, ui);
            true
        }
        DarkNode::Blend { mode, opacity } => {
            Grid::new(("bl_grid", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Mode:");
                ComboBox::from_id_salt(("bl_mode", node_ptr))
                    .selected_text(mode.label())
                    .show_ui(ui, |ui| {
                        for &m in BlendMode::ALL {
                            ui.selectable_value(mode, m, m.label());
                        }
                    });
                ui.end_row();
                ui.label("Opacity:");
                drag_val(ui, DragValue::new(opacity).range(0.0..=1.0).speed(0.01));
                ui.end_row();
            });
            true
        }
        _ => false,
    }
}

/// Bộ điều khiển Canvas 2D: thêm/xoá shape & text, sửa màu nền và thêm dòng karaoke.
fn canvas_controls(scene: &mut CanvasScene, node_ptr: usize, ui: &mut Ui) {
    Grid::new(("cv_bg", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
        ui.label("Background:");
        let mut has_bg = scene.background.is_some();
        if ui.checkbox(&mut has_bg, "Opaque").changed() {
            scene.background = if has_bg { Some([0.0, 0.0, 0.0, 1.0]) } else { None };
        }
        ui.end_row();
        if let Some(bg) = &mut scene.background {
            ui.label("Colour:");
            color_edit(ui, bg);
            ui.end_row();
        }
        ui.label("Shapes:");
        ui.label(scene.shapes.len().to_string());
        ui.end_row();
        ui.label("Texts:");
        ui.label(scene.texts.len().to_string());
        ui.end_row();
    });

    ui.horizontal(|ui| {
        if ui.button("+ Rect").clicked() {
            scene.shapes.push(CanvasShape::Rect {
                x: 0.25,
                y: 0.25,
                w: 0.5,
                h: 0.5,
                radius: 0.0,
                fill: [1.0, 0.0, 0.0, 1.0],
            });
        }
        if ui.button("+ Ellipse").clicked() {
            scene.shapes.push(CanvasShape::Ellipse {
                cx: 0.5,
                cy: 0.5,
                rx: 0.2,
                ry: 0.2,
                fill: [0.0, 1.0, 0.0, 1.0],
            });
        }
        if ui.button("+ Karaoke Text").clicked() {
            scene.texts.push(CanvasText {
                text: "KARAOKE".into(),
                x: 0.1,
                y: 0.8,
                size: 48.0,
                color: [1.0, 1.0, 0.0, 1.0],
                weight: 700,
                align: CanvasTextAlign::Left,
            });
        }
    });

    // Sửa nhanh văn bản karaoke đầu tiên (màu + nội dung).
    if let Some(t) = scene.texts.first_mut() {
        ui.horizontal(|ui| {
            ui.label("Text:");
            ui.add(egui::TextEdit::singleline(&mut t.text).desired_width(140.0));
        });
        Grid::new(("cv_t", node_ptr)).num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
            ui.label("Size:");
            drag_val(ui, DragValue::new(&mut t.size).range(4.0..=200.0).speed(0.5));
            ui.end_row();
            ui.label("Colour:");
            color_edit(ui, &mut t.color);
            ui.end_row();
        });
    }

    ui.horizontal(|ui| {
        if !scene.shapes.is_empty() && ui.button("− Last Shape").clicked() {
            scene.shapes.pop();
        }
        if !scene.texts.is_empty() && ui.button("− Last Text").clicked() {
            scene.texts.pop();
        }
    });
}

fn color_edit(ui: &mut Ui, rgba: &mut [f32; 4]) {
    let mut c = Color32::from_rgba_unmultiplied(
        (rgba[0].clamp(0.0, 1.0) * 255.0) as u8,
        (rgba[1].clamp(0.0, 1.0) * 255.0) as u8,
        (rgba[2].clamp(0.0, 1.0) * 255.0) as u8,
        (rgba[3].clamp(0.0, 1.0) * 255.0) as u8,
    );
    if ui.color_edit_button_srgba(&mut c).changed() {
        let [r, g, b, a] = c.to_srgba_unmultiplied();
        rgba[0] = f32::from(r) / 255.0;
        rgba[1] = f32::from(g) / 255.0;
        rgba[2] = f32::from(b) / 255.0;
        rgba[3] = f32::from(a) / 255.0;
    }
}
