//! Bộ điều khiển UI cho nhóm `Transform2D`, `CropMask` (`RoundedCrop`, `AlphaAdjust`) và `Blend`.

use egui::{ComboBox, DragValue, Grid, Ui};

use crate::node::{BlendMode, DarkNode};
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
