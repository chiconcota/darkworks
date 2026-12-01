//! Regression test: mở Panel NodeGraph, Nodes & Presets và Pop-out Gallery không bị deadlock Mutex.

use egui::vec2;
use egui_kittest::Harness;
use filmcraft_engine::Session;
use filmcraft_ui_egui::{FilmcraftApp, dock::PanelKind, panels::node_graph_browser};
use serde_json::json;

#[test]
fn node_graph_and_preset_library_render_without_deadlock() {
    let mut session = Session::default();
    session.execute("file.openDemoProject", json!({})).unwrap();
    let app = FilmcraftApp::new(session);
    let mut h = Harness::builder()
        .with_size(vec2(1280.0, 800.0))
        .allow_missing_glyphs()
        .build_eframe(move |_| app);
    h.run_steps(2);

    h.state_mut().ui.dock = craft_ui::docking::Layout {
        root: Some(craft_ui::docking::Node::Split {
            axis: craft_ui::layout::SplitAxis::Horizontal,
            size: craft_ui::layout::SplitSize::Ratio(0.5),
            first: Box::new(craft_ui::docking::Node::Tabs {
                panels: vec![PanelKind::NodeGraph],
                active: 0,
            }),
            second: Box::new(craft_ui::docking::Node::Tabs {
                panels: vec![PanelKind::NodeLibrary],
                active: 0,
            }),
        }),
        floating: vec![],
    };
    h.run_steps(4);
    assert!(h.state().ui_error.is_none());

    node_graph_browser::set_gallery_open(&h.ctx, true);
    h.run_steps(4);
    assert!(h.state().ui_error.is_none());
}
