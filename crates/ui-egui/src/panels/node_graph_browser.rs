//! Trình duyệt Preset & Node (`Nodes & Presets`) với Responsive Layout, Virtual Scroll,
//! Disk Cache Thumbnail, Favorites và Pop-out Gallery cho hàng trăm Preset.

use std::collections::HashSet;

use darkworks_node_graph_core::{LibraryCategory, PresetCatalogEntry, PresetSource};
use egui::{Align2, Color32, Rect, RichText, Sense, Ui, pos2, vec2};
use serde_json::json;

use super::node_graph;
use super::node_graph_presets::{self, PresetApplyMode};
use super::node_graph_thumb_cache::{
    get_or_render_thumb, load_library_prefs, record_recent, save_library_prefs,
};
pub use super::node_graph_thumb_cache::{collect_all_presets, collect_all_presets_with_state};
use crate::FilmcraftApp;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GridSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl GridSize {
    const fn card_dims(self) -> (f32, f32) {
        match self {
            Self::Small => (160.0, 128.0),
            Self::Medium => (210.0, 158.0),
            Self::Large => (270.0, 196.0),
        }
    }
}

#[derive(Clone)]
pub struct NodeBrowserState {
    pub search: String,
    pub category: LibraryCategory,
    pub apply_mode: PresetApplyMode,
    pub gallery_open: bool,
    pub grid_size: GridSize,
    pub prefs_loaded: bool,
    pub favorites: HashSet<String>,
    pub recent: Vec<String>,
}

impl Default for NodeBrowserState {
    fn default() -> Self {
        Self {
            search: String::new(),
            category: LibraryCategory::All,
            apply_mode: PresetApplyMode::Chain,
            gallery_open: false,
            grid_size: GridSize::Medium,
            prefs_loaded: false,
            favorites: HashSet::new(),
            recent: Vec::new(),
        }
    }
}

fn browser_state_id() -> egui::Id {
    egui::Id::unique("darkworks-node-preset-browser-state")
}

pub fn with_browser_state<R>(ctx: &egui::Context, f: impl FnOnce(&mut NodeBrowserState) -> R) -> R {
    let mut st = ctx
        .data(|d| d.get_temp::<NodeBrowserState>(browser_state_id()))
        .unwrap_or_default();
    let out = f(&mut st);
    ctx.data_mut(|d| d.insert_temp(browser_state_id(), st));
    out
}

pub fn set_gallery_open(ctx: &egui::Context, open: bool) {
    with_browser_state(ctx, |st| st.gallery_open = open);
}

fn ensure_prefs_loaded(app: &FilmcraftApp, st: &mut NodeBrowserState) {
    if !st.prefs_loaded {
        let (favs, recent) = load_library_prefs(app);
        st.favorites = favs;
        st.recent = recent;
        st.prefs_loaded = true;
    }
}

fn filter_entries(
    all: &[PresetCatalogEntry],
    st: &NodeBrowserState,
) -> Vec<PresetCatalogEntry> {
    all.iter()
        .filter(|e| {
            e.matches_category(st.category, st.favorites.contains(&e.id))
                && e.matches_query(&st.search)
        })
        .cloned()
        .collect()
}

fn apply_preset_everywhere(
    app: &mut FilmcraftApp,
    ctx: &egui::Context,
    st: &mut NodeBrowserState,
    entry: &PresetCatalogEntry,
    mode: PresetApplyMode,
    apply_to_selected_clip: bool,
) {
    record_recent(&mut st.recent, &entry.id);
    save_library_prefs(app, &st.favorites, &st.recent);

    if apply_to_selected_clip
        && let Some(seq) = app.session.active_sequence()
        && let Some(&clip_id) = app.session.state.selection.iter().find(|&&id| seq.find_item(id).is_some())
        && let Ok(doc_val) = serde_json::to_value(&entry.doc)
    {
        match app.session.execute(
            "nodeGraph.applyPresetToClip",
            json!({
                "clip": clip_id.0,
                "doc": doc_val,
                "chain": mode == PresetApplyMode::Chain,
                "name": entry.name,
            }),
        ) {
            Ok(_) => {
                app.ui.status = format!("✔ Đã áp Preset '{}' lên Clip đang chọn", entry.name);
            }
            Err(e) => {
                app.ui.status = format!("✖ {e}");
            }
        }
        return;
    }

    node_graph::with_state(ctx, |ng| {
        node_graph_presets::apply_graph_doc(ng, &entry.doc, &entry.name, mode);
    });
    app.ui.status = format!("✔ Đã nạp Preset '{}' vào Node Graph", entry.name);
}

fn draw_thumb_box(
    app: &mut FilmcraftApp,
    ui: &mut Ui,
    rect: Rect,
    entry: &PresetCatalogEntry,
    renders_this_frame: &mut usize,
) {
    let ctx = ui.ctx().clone();
    if let Some(tex) = get_or_render_thumb(app, &ctx, &entry.id, &entry.doc, renders_this_frame) {
        ui.painter().image(
            tex,
            rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        ui.painter().rect_filled(rect, 3.0, Color32::from_rgb(24, 30, 42));
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            "◈",
            egui::FontId::proportional(14.0),
            Color32::from_rgb(0, 210, 255),
        );
    }
}

enum CardAction {
    Apply(PresetCatalogEntry, PresetApplyMode, bool),
    ToggleFav(String),
    Drag(PresetCatalogEntry),
    DeleteUser(String),
}

fn attach_preset_context_menu(
    resp: egui::Response,
    entry: &PresetCatalogEntry,
    apply_mode: PresetApplyMode,
    is_fav: bool,
    action: &mut Option<CardAction>,
) {
    resp.context_menu(|ui| {
        if ui.button("➕ Chain vào Node Graph").clicked() {
            *action = Some(CardAction::Apply(entry.clone(), PresetApplyMode::Chain, false));
            ui.close();
        }
        if ui.button("🔄 Replace trong Node Graph").clicked() {
            *action = Some(CardAction::Apply(entry.clone(), PresetApplyMode::Replace, false));
            ui.close();
        }
        if ui.button("🎬 Áp lên Clip đang chọn").clicked() {
            *action = Some(CardAction::Apply(entry.clone(), apply_mode, true));
            ui.close();
        }
        if ui.button(if is_fav { "☆ Bỏ Yêu thích" } else { "★ Thêm Yêu thích" }).clicked() {
            *action = Some(CardAction::ToggleFav(entry.id.clone()));
            ui.close();
        }
        if entry.source == PresetSource::User {
            ui.separator();
            if ui.button(RichText::new("🗑 Xóa khỏi thư viện").color(Color32::from_rgb(255, 110, 110))).clicked() {
                *action = Some(CardAction::DeleteUser(entry.id.clone()));
                ui.close();
            }
        }
    });
}

fn render_compact_list(
    app: &mut FilmcraftApp,
    ui: &mut Ui,
    filtered: &[PresetCatalogEntry],
    favorites: &HashSet<String>,
    apply_mode: PresetApplyMode,
    renders_this_frame: &mut usize,
) -> Option<CardAction> {
    let mut action: Option<CardAction> = None;
    let row_h = 50.0;
    egui::ScrollArea::vertical()
        .id_salt("dw-browser-compact-scroll")
        .auto_shrink([false, false])
        .show_rows(ui, row_h, filtered.len(), |ui, range| {
            for idx in range {
                let entry = &filtered[idx];
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), row_h - 4.0), Sense::click_and_drag());
                let bg = if resp.hovered() {
                    Color32::from_rgb(30, 41, 59)
                } else {
                    Color32::from_rgb(24, 29, 39)
                };
                ui.painter().rect_filled(r, 5.0, bg);
                ui.painter().rect_stroke(
                    r,
                    5.0,
                    egui::Stroke::new(1.0, if resp.hovered() { Color32::from_rgb(0, 210, 255) } else { Color32::from_rgb(40, 48, 66) }),
                    egui::StrokeKind::Inside,
                );
                let thumb_r = Rect::from_min_size(r.min + vec2(5.0, 4.0), vec2(68.0, 38.0));
                draw_thumb_box(app, ui, thumb_r, entry, renders_this_frame);

                let text_x = thumb_r.max.x + 8.0;
                let text_clip = Rect::from_min_max(
                    pos2(text_x, r.min.y),
                    pos2((r.max.x - 28.0).max(text_x), r.max.y),
                );
                let text_painter = ui.painter().with_clip_rect(text_clip);
                text_painter.text(
                    pos2(text_x, r.min.y + 15.0),
                    Align2::LEFT_CENTER,
                    &entry.name,
                    egui::FontId::proportional(11.5),
                    Color32::from_rgb(241, 245, 249),
                );
                text_painter.text(
                    pos2(text_x, r.min.y + 32.0),
                    Align2::LEFT_CENTER,
                    &entry.category,
                    egui::FontId::proportional(10.0),
                    Color32::from_rgb(148, 163, 184),
                );

                let is_fav = favorites.contains(&entry.id);
                let star_r = Rect::from_center_size(pos2(r.max.x - 16.0, r.center().y), vec2(22.0, 22.0));
                let star_resp = ui.interact(star_r, egui::Id::unique(("dw-fav", &entry.id)), Sense::click());
                ui.painter().text(
                    star_r.center(),
                    Align2::CENTER_CENTER,
                    if is_fav { "★" } else { "☆" },
                    egui::FontId::proportional(13.0),
                    if is_fav { Color32::from_rgb(245, 158, 11) } else { Color32::from_rgb(100, 116, 139) },
                );
                if star_resp.clicked() {
                    action = Some(CardAction::ToggleFav(entry.id.clone()));
                }

                if resp.drag_started_by(egui::PointerButton::Primary) {
                    action = Some(CardAction::Drag(entry.clone()));
                } else if resp.double_clicked() {
                    action = Some(CardAction::Apply(entry.clone(), apply_mode, false));
                }
                let tip = format!("{}\n\nDouble-click: Nạp Node Graph | Kéo thả: Thả lên Clip Timeline", entry.description);
                attach_preset_context_menu(resp.on_hover_text(tip), entry, apply_mode, is_fav, &mut action);
                ui.add_space(4.0);
            }
        });
    action
}

fn render_virtual_grid(
    app: &mut FilmcraftApp,
    ui: &mut Ui,
    salt: &str,
    filtered: &[PresetCatalogEntry],
    st: &NodeBrowserState,
    renders_this_frame: &mut usize,
) -> Option<CardAction> {
    let mut action: Option<CardAction> = None;
    let gap = 8.0;
    let (base_cw, base_ch) = st.grid_size.card_dims();
    // Chừa khoảng trống nhỏ bên phải cho thanh cuộn dọc để thẻ không bị cắt mép.
    let avail_w = (ui.available_width() - 12.0).max(120.0);
    let (cols, cw, ch) = if avail_w >= 2.0 * base_cw + gap {
        let cols = (((avail_w + gap) / (base_cw + gap)).floor() as usize).max(2);
        (cols, base_cw, base_ch)
    } else if avail_w >= 290.0 {
        let cw = ((avail_w - gap) * 0.5).floor();
        let ch = (cw * (9.0 / 16.0) + 42.0).round();
        (2, cw, ch)
    } else {
        let cw = avail_w.min(base_cw).max(120.0);
        let ch = (cw * (9.0 / 16.0) + 42.0).round();
        (1, cw, ch)
    };
    let rows = filtered.len().div_ceil(cols);
    let thumb_h = (ch - 44.0).max(56.0);

    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(gap, gap);
        egui::ScrollArea::vertical()
            .id_salt(salt)
            .auto_shrink([false, false])
            .show_rows(ui, ch, rows, |ui, row_range| {
                for r_idx in row_range {
                    ui.horizontal(|ui| {
                        for c_idx in 0..cols {
                            let idx = r_idx * cols + c_idx;
                            let Some(entry) = filtered.get(idx) else {
                                break;
                            };
                            let (card_r, resp) =
                                ui.allocate_exact_size(vec2(cw, ch), Sense::click_and_drag());
                            let bg = if resp.hovered() { Color32::from_rgb(28, 39, 58) } else { Color32::from_rgb(23, 28, 38) };
                            ui.painter().rect_filled(card_r, 7.0, bg);
                            ui.painter().rect_stroke(
                                card_r,
                                7.0,
                                egui::Stroke::new(
                                    if resp.hovered() { 1.6 } else { 1.0 },
                                    if resp.hovered() { Color32::from_rgb(0, 210, 255) } else { Color32::from_rgb(42, 50, 68) },
                                ),
                                egui::StrokeKind::Inside,
                            );
                            let pic = Rect::from_min_size(card_r.min + vec2(6.0, 6.0), vec2(cw - 12.0, thumb_h));
                            draw_thumb_box(app, ui, pic, entry, renders_this_frame);

                            let is_fav = st.favorites.contains(&entry.id);
                            let star_r = Rect::from_center_size(pos2(pic.max.x - 13.0, pic.min.y + 13.0), vec2(20.0, 20.0));
                            ui.painter().rect_filled(star_r, 10.0, Color32::from_black_alpha(180));
                            let star_resp = ui.interact(star_r, egui::Id::unique((salt, "fav", &entry.id)), Sense::click());
                            ui.painter().text(
                                star_r.center(),
                                Align2::CENTER_CENTER,
                                if is_fav { "★" } else { "☆" },
                                egui::FontId::proportional(12.0),
                                if is_fav { Color32::from_rgb(245, 158, 11) } else { Color32::from_rgb(203, 213, 225) },
                            );
                            if star_resp.clicked() {
                                action = Some(CardAction::ToggleFav(entry.id.clone()));
                            }

                            let text_clip = Rect::from_min_max(pos2(card_r.min.x + 6.0, pic.max.y), pos2(card_r.max.x - 6.0, card_r.max.y));
                            let text_painter = ui.painter().with_clip_rect(text_clip);
                            text_painter.text(pos2(card_r.min.x + 8.0, pic.max.y + 13.0), Align2::LEFT_CENTER, &entry.name, egui::FontId::proportional(11.5), Color32::from_rgb(248, 250, 252));
                            text_painter.text(pos2(card_r.min.x + 8.0, pic.max.y + 29.0), Align2::LEFT_CENTER, &entry.category, egui::FontId::proportional(10.0), Color32::from_rgb(148, 163, 184));

                            if resp.drag_started_by(egui::PointerButton::Primary) {
                                action = Some(CardAction::Drag(entry.clone()));
                            } else if resp.double_clicked() {
                                action = Some(CardAction::Apply(entry.clone(), st.apply_mode, false));
                            }
                            let tip = format!("{}\n\nDouble-click: Áp vào Node Graph | Kéo thả: Thả lên Clip Timeline", entry.description);
                            attach_preset_context_menu(resp.on_hover_text(tip), entry, st.apply_mode, is_fav, &mut action);
                        }
                    });
                }
            });
    });
    action
}

struct SplitBrowserPane<'a> {
    body_rect: Rect,
    sidebar_w: f32,
    cats_salt: &'a str,
    grid_salt: &'a str,
}

fn render_sidebar_and_grid(
    app: &mut FilmcraftApp,
    ui: &mut Ui,
    pane: SplitBrowserPane<'_>,
    all: &[PresetCatalogEntry],
    filtered: &[PresetCatalogEntry],
    st: &mut NodeBrowserState,
    renders_this_frame: &mut usize,
) -> Option<CardAction> {
    let SplitBrowserPane { body_rect, sidebar_w, cats_salt, grid_salt } = pane;
    if body_rect.height() <= 8.0 || body_rect.width() <= 8.0 {
        return None;
    }
    let clamped_sidebar_w = sidebar_w.min((body_rect.width() * 0.42).max(110.0));
    let left_rect = Rect::from_min_max(body_rect.min, pos2((body_rect.min.x + clamped_sidebar_w).min(body_rect.max.x), body_rect.max.y));
    let sep_x = (left_rect.max.x + 4.0).min(body_rect.max.x);
    ui.painter().line_segment([pos2(sep_x, body_rect.min.y), pos2(sep_x, body_rect.max.y)], ui.visuals().widgets.noninteractive.bg_stroke);
    let right_rect = Rect::from_min_max(pos2((sep_x + 5.0).min(body_rect.max.x), body_rect.min.y), body_rect.max);

    let mut left_ui = ui.new_child(egui::UiBuilder::new().max_rect(left_rect).id_salt((cats_salt, "pane")));
    left_ui.set_clip_rect(left_rect);
    egui::ScrollArea::vertical().id_salt(cats_salt).auto_shrink([false, false]).show(&mut left_ui, |ui| {
        for &cat in &LibraryCategory::SIDEBAR {
            let cnt = all.iter().filter(|e| e.matches_category(cat, st.favorites.contains(&e.id))).count();
            if ui.selectable_label(st.category == cat, format!("{} ({cnt})", cat.label())).clicked() {
                st.category = cat;
            }
        }
    });

    let mut right_ui = ui.new_child(egui::UiBuilder::new().max_rect(right_rect).id_salt((grid_salt, "pane")));
    right_ui.set_clip_rect(right_rect);
    render_virtual_grid(app, &mut right_ui, grid_salt, filtered, st, renders_this_frame)
}

fn handle_card_action(
    app: &mut FilmcraftApp,
    ui: &Ui,
    st: &mut NodeBrowserState,
    action: CardAction,
    close_gallery_on_drag: bool,
) {
    match action {
        CardAction::ToggleFav(id) => {
            if !st.favorites.remove(&id) {
                st.favorites.insert(id);
            }
            save_library_prefs(app, &st.favorites, &st.recent);
        }
        CardAction::Apply(entry, mode, to_clip) => {
            apply_preset_everywhere(app, ui.ctx(), st, &entry, mode, to_clip);
        }
        CardAction::Drag(entry) => {
            crate::panels::start_drag_node_preset(ui, &entry.name, entry.doc);
            if close_gallery_on_drag {
                st.gallery_open = false;
            }
        }
        CardAction::DeleteUser(id) => match node_graph_presets::delete_user_preset_by_id(app, ui.ctx(), &id) {
            Ok(fname) => {
                st.favorites.remove(&id);
                st.recent.retain(|r| r != &id);
                save_library_prefs(app, &st.favorites, &st.recent);
                app.ui.status = format!("🗑 Đã xóa User Preset: {fname}");
            }
            Err(e) => {
                app.ui.status = format!("✖ {e}");
            }
        },
    }
}

/// Hiển thị Panel `Nodes & Presets` (`PanelKind::NodeLibrary`), tự thích ứng theo độ rộng panel.
pub fn show_panel(app: &mut FilmcraftApp, ui: &mut Ui, rect: Rect) {
    let ctx = ui.ctx().clone();
    let all = collect_all_presets(app, &ctx);
    let mut st = with_browser_state(&ctx, |s| {
        ensure_prefs_loaded(app, s);
        s.clone()
    });

    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt("dw-node-lib-panel"));
    let ui = &mut child;
    ui.set_clip_rect(rect);

    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut st.search)
                .hint_text("🔍 Tìm preset / hiệu ứng...")
                .desired_width((rect.width() - 138.0).max(90.0)),
        );
        if ui
            .button(RichText::new("⛶ Gallery").strong().color(Color32::from_rgb(0, 210, 255)))
            .on_hover_text("Mở cửa sổ Gallery lớn để duyệt hàng trăm Preset")
            .clicked()
        {
            st.gallery_open = true;
        }
    });

    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Áp:").small().weak());
        ui.selectable_value(&mut st.apply_mode, PresetApplyMode::Chain, "➕ Chain");
        ui.selectable_value(&mut st.apply_mode, PresetApplyMode::Replace, "🔄 Replace");
    });

    let wide = rect.width() >= 480.0;
    let filtered = filter_entries(&all, &st);
    let mut renders_this_frame = 0usize;

    let pending_action = if !wide {
        ui.horizontal_wrapped(|ui| {
            for cat in [
                LibraryCategory::All,
                LibraryCategory::Favorites,
                LibraryCategory::ColorGrade,
                LibraryCategory::BlurGlow,
                LibraryCategory::DistortStylize,
                LibraryCategory::KeyerMatte,
                LibraryCategory::UserPresets,
            ] {
                let sel = st.category == cat;
                if ui.selectable_label(sel, RichText::new(cat.short_label()).small()).clicked() {
                    st.category = cat;
                }
            }
        });
        ui.separator();
        render_compact_list(app, ui, &filtered, &st.favorites, st.apply_mode, &mut renders_this_frame)
    } else {
        ui.separator();
        let pane = SplitBrowserPane {
            body_rect: ui.available_rect_before_wrap(),
            sidebar_w: 168.0,
            cats_salt: "dw-panel-cats",
            grid_salt: "dw-panel-grid",
        };
        render_sidebar_and_grid(app, ui, pane, &all, &filtered, &mut st, &mut renders_this_frame)
    };

    if let Some(act) = pending_action {
        handle_card_action(app, ui, &mut st, act, false);
    }
    ctx.data_mut(|d| d.insert_temp(browser_state_id(), st));
}

/// Hiển thị cửa sổ Pop-out Gallery lớn (~82% màn hình) để duyệt 200–500+ Presets mượt 60 FPS.
pub fn show_gallery_modal(app: &mut FilmcraftApp, ctx: &egui::Context) {
    let is_open = with_browser_state(ctx, |s| s.gallery_open);
    if !is_open {
        return;
    }

    let all = collect_all_presets(app, ctx);
    let mut st = with_browser_state(ctx, |s| {
        ensure_prefs_loaded(app, s);
        s.clone()
    });

    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        st.gallery_open = false;
        ctx.data_mut(|d| d.insert_temp(browser_state_id(), st));
        return;
    }

    let screen = ctx.content_rect();
    let modal_size = vec2(
        (screen.width() * 0.84).min(1580.0).min((screen.width() - 24.0).max(280.0)),
        (screen.height() * 0.84).min(920.0).min((screen.height() - 24.0).max(240.0)),
    );
    let filtered = filter_entries(&all, &st);
    let mut renders_this_frame = 0usize;

    egui::Area::new(egui::Id::unique("darkworks-preset-gallery-backdrop"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (r, _) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(r, 0.0, Color32::from_black_alpha(150));
        });

    egui::Area::new(egui::Id::unique("darkworks-preset-gallery-modal"))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .show(ctx, |ui| {
            egui::Frame::window(ui.style())
                .fill(Color32::from_rgb(20, 24, 33))
                .stroke(egui::Stroke::new(1.8, Color32::from_rgb(0, 210, 255)))
                .corner_radius(10.0)
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.set_min_size(modal_size);
                    ui.set_max_size(modal_size);

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("📚 DARKWORKS PRESET GALLERY ({} items)", all.len()))
                                .strong()
                                .size(15.0)
                                .color(Color32::from_rgb(0, 210, 255)),
                        );
                        ui.add_space(12.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut st.search)
                                .hint_text("🔍 Tìm tên, tag hoặc hiệu ứng cũ (vd: lumetri, glow, sepia)...")
                                .desired_width((modal_size.x * 0.30).max(200.0)),
                        );
                        ui.selectable_value(&mut st.apply_mode, PresetApplyMode::Chain, "➕ Chain");
                        ui.selectable_value(&mut st.apply_mode, PresetApplyMode::Replace, "🔄 Replace");
                        ui.selectable_value(&mut st.grid_size, GridSize::Small, "S");
                        ui.selectable_value(&mut st.grid_size, GridSize::Medium, "M");
                        ui.selectable_value(&mut st.grid_size, GridSize::Large, "L");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("✕ Đóng").clicked() {
                                st.gallery_open = false;
                            }
                        });
                    });
                    ui.separator();

                    let body_h = (modal_size.y - 84.0).max(200.0);
                    let (body_rect, _) = ui.allocate_exact_size(vec2(ui.available_width().max(200.0), body_h), Sense::hover());
                    let pane = SplitBrowserPane {
                        body_rect,
                        sidebar_w: 205.0,
                        cats_salt: "dw-gallery-cats",
                        grid_salt: "dw-gallery-grid",
                    };
                    let pending_action = render_sidebar_and_grid(
                        app,
                        ui,
                        pane,
                        &all,
                        &filtered,
                        &mut st,
                        &mut renders_this_frame,
                    );

                    ui.separator();
                    ui.label(
                        RichText::new(format!(
                            "Hiển thị {} kết quả (Virtual Scroll + Disk Cache) • Double-click: Áp • Kéo thẻ ra ngoài để thả thẳng lên Clip Timeline",
                            filtered.len()
                        ))
                        .small()
                        .weak(),
                    );

                    if let Some(act) = pending_action {
                        handle_card_action(app, ui, &mut st, act, true);
                    }
                });
        });

    ctx.data_mut(|d| d.insert_temp(browser_state_id(), st));
}
