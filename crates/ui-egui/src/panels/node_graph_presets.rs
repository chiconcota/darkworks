//! Quản lý Lưu, Xuất/Nhập file `.preset.json` và Thư viện User Presets dùng chung giữa các Project.

use std::path::{Path, PathBuf};

use darkworks_node_graph::{
    NodeGraphDoc, NodeGraphPresetDoc, chain_node_graphs_with_label, doc_from_snarl,
    ensure_preset_extension, ensure_preset_visual_group, sanitize_preset_filename, snarl_from_doc,
};
use egui::{RichText, Ui, vec2};

use super::node_graph::{self, NodeGraphState};
use super::node_graph_groups::PendingGroupFit;
use crate::FilmcraftApp;
use crate::native_dialogs::FileDialog;

/// Chế độ nạp Preset vào đồ thị hiện tại.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PresetApplyMode {
    /// Thay thế toàn bộ đồ thị hiện tại (tách về chế độ Nháp để không ghi đè clip cũ).
    #[default]
    Replace,
    /// Nối tiếp hiệu ứng của Preset vào trước `Final Output` của đồ thị đang mở.
    Chain,
}

/// Một User Preset (hoặc Preset thuộc gói thương mại `Pack`) được quét từ `<data_dir>/Node Presets/`.
#[derive(Debug, Clone)]
pub struct UserPresetEntry {
    pub path: PathBuf,
    /// Đường dẫn tương đối so với `<data_dir>/Node Presets/` (vd: `"TikTok Pack/neon.preset.json"`).
    pub rel_path: String,
    pub doc: NodeGraphPresetDoc,
}

impl UserPresetEntry {
    /// Tên gói (ưu tiên trường `pack` trong JSON; nếu nằm trong thư mục con thì lấy tên thư mục cấp 1).
    #[must_use]
    pub fn pack_label(&self) -> String {
        if !self.doc.pack.trim().is_empty() {
            return self.doc.pack.trim().to_string();
        }
        if let Some((folder, _)) = self.rel_path.split_once('/') {
            return folder.to_string();
        }
        String::new()
    }
}

/// Trạng thái UI của tính năng Lưu / Nạp Preset.
#[derive(Debug, Clone)]
pub struct PresetUiState {
    pub apply_mode: PresetApplyMode,
    pub show_save_dialog: bool,
    pub save_name: String,
    pub save_category: String,
    pub save_description: String,
    pub user_presets: Vec<UserPresetEntry>,
    pub presets_loaded: bool,
}

impl Default for PresetUiState {
    fn default() -> Self {
        Self {
            apply_mode: PresetApplyMode::Replace,
            show_save_dialog: false,
            save_name: String::new(),
            save_category: "Custom".to_string(),
            save_description: String::new(),
            user_presets: Vec::new(),
            presets_loaded: false,
        }
    }
}

/// Trả về thư mục lưu User Node Presets dùng chung toàn hệ thống (không phụ thuộc project).
pub fn user_presets_dir(app: &FilmcraftApp) -> Option<PathBuf> {
    app.session
        .presets
        .data_dir()
        .map(|d| d.join("Node Presets"))
        .or_else(|| filmcraft_engine::autosave::default_data_dir().map(|d| d.join("Node Presets")))
}

fn scan_user_presets_recursive(dir: &Path, root: &Path, out: &mut Vec<UserPresetEntry>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if file_name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            scan_user_presets_recursive(&path, root, out);
            continue;
        }
        if !path.is_file() {
            continue;
        }
        let is_json = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
        if !is_json {
            continue;
        }
        if let Ok(doc) = NodeGraphPresetDoc::load_from_file(&path) {
            let rel_path = path
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| file_name.to_string());
            out.push(UserPresetEntry { path, rel_path, doc });
        }
    }
}

/// Quét đệ quy toàn bộ file `.preset.json` / `.json` và các thư mục Pack trong `<data_dir>/Node Presets`.
pub fn refresh_user_presets(app: &FilmcraftApp, ui_state: &mut PresetUiState) {
    ui_state.user_presets.clear();
    ui_state.presets_loaded = true;
    let Some(dir) = user_presets_dir(app) else {
        return;
    };
    scan_user_presets_recursive(&dir, &dir, &mut ui_state.user_presets);
    ui_state.user_presets.sort_by(|a, b| {
        a.pack_label()
            .cmp(&b.pack_label())
            .then_with(|| a.doc.category.cmp(&b.doc.category))
            .then_with(|| a.doc.name.cmp(&b.doc.name))
    });
}

/// Xóa một User Preset khỏi thư mục dùng chung dựa theo catalog ID (`"user:<rel_path>"`).
pub fn delete_user_preset_by_id(
    app: &mut FilmcraftApp,
    ctx: &egui::Context,
    preset_id: &str,
) -> Result<String, String> {
    let Some(rel_path) = preset_id.strip_prefix("user:") else {
        return Err("Chỉ có thể xóa Preset do người dùng lưu".to_string());
    };
    if rel_path.is_empty()
        || rel_path.starts_with('/')
        || rel_path.contains('\\')
        || rel_path.split('/').any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err("Đường dẫn file Preset không hợp lệ".to_string());
    }
    let Some(dir) = user_presets_dir(app) else {
        return Err("Không xác định được thư mục User Presets".to_string());
    };
    let mut path = dir;
    for seg in rel_path.split('/') {
        path.push(seg);
    }
    std::fs::remove_file(&path).map_err(|e| format!("Không thể xóa Preset: {e}"))?;
    node_graph::with_state(ctx, |ng| {
        refresh_user_presets(app, &mut ng.preset_ui);
        ng.status_message = format!("🗑 Đã xóa Preset: {rel_path}");
    });
    Ok(rel_path.to_string())
}

/// Menu gọn quản lý file Preset (`Save`, `Export`, `Import`, mở thư mục & quét lại),
/// thay cho menu danh sách `Load Preset` vốn đã chuyển sang `Nodes & Presets` / `Gallery`.
pub fn render_preset_actions_menu(app: &mut FilmcraftApp, ui: &mut Ui, state: &mut NodeGraphState) {
    let mut reveal_dir: Option<PathBuf> = None;
    let mut should_import = false;
    let mut should_save = false;
    let mut should_export = false;

    ui.menu_button("💾 Preset", |ui| {
        if ui.button("💾 Lưu vào Thư viện / Xuất file…").clicked() {
            should_save = true;
            ui.close();
        }
        if ui.button("📤 Export ra file .preset.json…").clicked() {
            should_export = true;
            ui.close();
        }
        if ui.button("📥 Import từ file .preset.json…").clicked() {
            should_import = true;
            ui.close();
        }
        ui.separator();
        if ui.button("📂 Mở thư mục User Presets").clicked()
            && let Some(dir) = user_presets_dir(app)
        {
            let _ = std::fs::create_dir_all(&dir);
            reveal_dir = Some(dir);
            ui.close();
        }
        if ui.button("🔄 Quét lại thư mục Presets").clicked() {
            refresh_user_presets(app, &mut state.preset_ui);
            state.status_message = format!("🔄 Đã quét lại {} User Presets", state.preset_ui.user_presets.len());
            ui.close();
        }
    });

    if should_save {
        open_save_preset_dialog(state);
    }
    if should_export {
        let default_name = state
            .groups
            .first()
            .map(|g| g.title.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Darkworks Exported Preset".to_string());
        trigger_export_preset_dialog(
            app,
            ui.ctx(),
            state,
            &default_name,
            "Custom",
            "Exported from Darkworks Node Graph",
        );
    }
    if should_import {
        trigger_import_preset_dialog(app, ui.ctx());
    }
    if let Some(dir) = reveal_dir
        && let Err(e) = crate::panels::menu_dialogs::open_path(app, ui.ctx(), &dir.to_string_lossy(), false)
    {
        state.status_message = format!("✖ Không mở được thư mục Presets: {e}");
    }
}

/// Áp dụng một [`NodeGraphDoc`] vào `NodeGraphState` theo chế độ `Replace` hoặc `Chain`.
pub fn apply_graph_doc(
    state: &mut NodeGraphState,
    incoming_doc: &NodeGraphDoc,
    label: &str,
    mode: PresetApplyMode,
) {
    state.push_undo();
    let final_doc = match mode {
        PresetApplyMode::Replace => {
            state.detach_to_scratchpad();
            ensure_preset_visual_group(incoming_doc, label, 0)
        }
        PresetApplyMode::Chain => {
            let current = doc_from_snarl(&state.snarl, &state.groups, &state.custom_titles);
            chain_node_graphs_with_label(&current, incoming_doc, Some(label))
        }
    };
    let (snarl, groups, custom_titles) = snarl_from_doc(&final_doc);
    let added_group_idx = groups.len().checked_sub(1);
    state.snarl = snarl;
    state.groups = groups;
    state.custom_titles = custom_titles;
    state.node_rects.clear();
    state.pending_group_fits.clear();
    match mode {
        PresetApplyMode::Replace if !state.groups.is_empty() => {
            state.pending_group_fits.push(PendingGroupFit::AllGroups);
        }
        PresetApplyMode::Chain => {
            if let Some(idx) = added_group_idx {
                state.pending_group_fits.push(PendingGroupFit::ByGroupIndex(idx));
            }
        }
        _ => {}
    }
    state.selected_group = None;
    state.last_hovered_group = None;
    state.status_message = match mode {
        PresetApplyMode::Replace => format!(
            "Đã nạp Preset '{label}' (Nháp — bấm 'Add as FX Clip' hoặc 'Apply to Clip')"
        ),
        PresetApplyMode::Chain => format!("✔ Đã nối tiếp Preset '{label}' trước Final Output"),
    };
}

/// Mở hộp thoại Lưu Preset vào Thư viện dùng chung hoặc Xuất file `.preset.json`.
pub fn open_save_preset_dialog(state: &mut NodeGraphState) {
    if state.preset_ui.save_name.trim().is_empty() {
        let suggested = state
            .groups
            .first()
            .map(|g| g.title.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| {
                if !state.bound_clip_name.trim().is_empty() {
                    Some(format!("{} Preset", state.bound_clip_name.trim()))
                } else {
                    None
                }
            })
            .unwrap_or_else(|| "My Node Preset".to_string());
        state.preset_ui.save_name = suggested;
    }
    if state.preset_ui.save_category.trim().is_empty() {
        state.preset_ui.save_category = "Custom".to_string();
    }
    state.preset_ui.show_save_dialog = true;
}

/// Mở hộp thoại `Save As` để xuất file `.preset.json` ra vị trí bất kỳ trên ổ đĩa.
pub fn trigger_export_preset_dialog(
    app: &mut FilmcraftApp,
    ctx: &egui::Context,
    state: &mut NodeGraphState,
    name: &str,
    category: &str,
    description: &str,
) {
    let graph = doc_from_snarl(&state.snarl, &state.groups, &state.custom_titles);
    if graph.is_empty() {
        state.status_message = "✖ Đồ thị đang rỗng, chưa thể xuất Preset".to_string();
        return;
    }
    let clean_name = if name.trim().is_empty() {
        "Darkworks Preset"
    } else {
        name.trim()
    };
    let preset = NodeGraphPresetDoc::new(clean_name, category.trim(), description.trim(), graph);
    let suggested = sanitize_preset_filename(clean_name);
    let ctx_clone = ctx.clone();

    app.pick_ui(
        FileDialog::save_as_named("Darkworks Node Preset", &["json"], &suggested),
        move |_app, paths| {
            let Some(raw_path) = paths.into_iter().next() else {
                return;
            };
            let final_path = ensure_preset_extension(&raw_path);
            let msg = match preset.save_to_file(Path::new(&final_path)) {
                Ok(()) => format!("✔ Đã xuất Preset ra file: {final_path}"),
                Err(e) => format!("✖ Lỗi xuất Preset: {e}"),
            };
            node_graph::with_state(&ctx_clone, |st| {
                st.status_message = msg;
            });
            ctx_clone.request_repaint();
        },
    );
}

/// Mở hộp thoại `Open File` để nạp file `.preset.json` từ ổ đĩa vào chế độ Nháp.
pub fn trigger_import_preset_dialog(app: &mut FilmcraftApp, ctx: &egui::Context) {
    let ctx_clone = ctx.clone();
    app.pick_ui(
        FileDialog::open_file("Darkworks Node Preset", &["json"]),
        move |_app, paths| {
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            match NodeGraphPresetDoc::load_from_file(Path::new(&path)) {
                Ok(preset) => {
                    node_graph::with_state(&ctx_clone, |st| {
                        apply_graph_doc(st, &preset.graph, &preset.name, PresetApplyMode::Replace);
                        st.status_message = format!(
                            "✔ Đã Import Preset '{}' từ file (Chế độ Nháp)",
                            preset.name
                        );
                    });
                }
                Err(e) => {
                    node_graph::with_state(&ctx_clone, |st| {
                        st.status_message = format!("✖ Không thể đọc file Preset: {e}");
                    });
                }
            }
            ctx_clone.request_repaint();
        },
    );
}



/// Hiển thị cửa sổ modal Lưu Preset vào Thư viện (dùng chung các Project) hoặc Export ra file rời.
pub fn show_save_preset_dialog(
    app: &mut FilmcraftApp,
    state: &mut NodeGraphState,
    ctx: &egui::Context,
) {
    if !state.preset_ui.show_save_dialog {
        return;
    }
    let mut open = state.preset_ui.show_save_dialog;
    let mut save_to_library = false;
    let mut export_to_file = false;
    let mut copy_clipboard = false;

    egui::Window::new("💾 Lưu Node Graph Preset")
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .default_size(vec2(420.0, 260.0))
        .show(ctx, |ui| {
            ui.label(
                RichText::new("Preset được lưu dạng .preset.json độc lập — dùng lại ở mọi Project khác.")
                    .small()
                    .weak(),
            );
            ui.add_space(6.0);

            egui::Grid::new("save_preset_grid")
                .num_columns(2)
                .spacing([8.0, 6.0])
                .show(ui, |ui| {
                    ui.label("Tên Preset:");
                    ui.text_edit_singleline(&mut state.preset_ui.save_name);
                    ui.end_row();

                    ui.label("Phân loại:");
                    ui.horizontal(|ui| {
                        ui.text_edit_singleline(&mut state.preset_ui.save_category);
                    });
                    ui.end_row();
                });

            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Gợi ý:").small().weak());
                for cat in ["Custom", "Color", "Blur & Glow", "Overlay / Text", "Audio FX"] {
                    if ui.small_button(cat).clicked() {
                        state.preset_ui.save_category = cat.to_string();
                    }
                }
            });

            ui.add_space(4.0);
            ui.label("Mô tả:");
            ui.add(
                egui::TextEdit::multiline(&mut state.preset_ui.save_description)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY),
            );

            let preview_file = sanitize_preset_filename(&state.preset_ui.save_name);
            if let Some(dir) = user_presets_dir(app) {
                ui.label(
                    RichText::new(format!("Thư mục chung: {}/{}", dir.display(), preview_file))
                        .small()
                        .weak(),
                );
            }

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button(RichText::new("📚 Lưu vào Thư viện").strong()).clicked() {
                    save_to_library = true;
                }
                if ui.button("💾 Xuất file .preset.json…").clicked() {
                    export_to_file = true;
                }
                if ui.button("📋 Copy JSON").clicked() {
                    copy_clipboard = true;
                }
            });
        });

    if save_to_library {
        let graph = doc_from_snarl(&state.snarl, &state.groups, &state.custom_titles);
        if graph.is_empty() {
            state.status_message = "✖ Đồ thị đang rỗng, chưa thể lưu Preset".to_string();
        } else if let Some(dir) = user_presets_dir(app) {
            let name = if state.preset_ui.save_name.trim().is_empty() {
                "Custom Preset".to_string()
            } else {
                state.preset_ui.save_name.trim().to_string()
            };
            let cat = if state.preset_ui.save_category.trim().is_empty() {
                "Custom".to_string()
            } else {
                state.preset_ui.save_category.trim().to_string()
            };
            let desc = state.preset_ui.save_description.trim().to_string();
            let preset = NodeGraphPresetDoc::new(name.clone(), cat, desc, graph);
            let file_path = dir.join(sanitize_preset_filename(&name));
            match preset.save_to_file(&file_path) {
                Ok(()) => {
                    refresh_user_presets(app, &mut state.preset_ui);
                    state.status_message =
                        format!("✔ Đã lưu Preset '{name}' vào Thư viện dùng chung ({})", file_path.display());
                    open = false;
                }
                Err(e) => {
                    state.status_message = format!("✖ Lỗi lưu Preset: {e}");
                }
            }
        } else {
            state.status_message = "✖ Không tìm thấy thư mục dữ liệu ứng dụng để lưu Preset".to_string();
        }
    }

    if export_to_file {
        let name = state.preset_ui.save_name.clone();
        let cat = state.preset_ui.save_category.clone();
        let desc = state.preset_ui.save_description.clone();
        trigger_export_preset_dialog(app, ctx, state, &name, &cat, &desc);
        open = false;
    }

    if copy_clipboard {
        let graph = doc_from_snarl(&state.snarl, &state.groups, &state.custom_titles);
        let name = if state.preset_ui.save_name.trim().is_empty() {
            "Darkworks Preset"
        } else {
            state.preset_ui.save_name.trim()
        };
        let preset = NodeGraphPresetDoc::new(
            name,
            state.preset_ui.save_category.trim(),
            state.preset_ui.save_description.trim(),
            graph,
        );
        if let Ok(json) = preset.to_json_string() {
            ctx.copy_text(json);
            state.status_message = "✔ Đã copy Preset JSON đầy đủ (kèm dây nối) vào Clipboard".to_string();
        }
    }

    state.preset_ui.show_save_dialog = open;
}
