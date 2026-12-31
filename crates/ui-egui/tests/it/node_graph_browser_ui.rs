//! Regression test: mở Panel NodeGraph, Nodes & Presets và Pop-out Gallery không bị deadlock Mutex.

use darkworks_node_graph_core::{DarkNode, NodeEntry, NodeGraphDoc, NodeGraphPresetDoc, NodeWire};
use egui::vec2;
use egui_kittest::Harness;
use filmcraft_engine::Session;
use filmcraft_ui_egui::{
    FilmcraftApp,
    dock::PanelKind,
    panels::{node_graph_browser, node_graph_presets},
};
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

#[test]
fn user_preset_packs_scan_recursively_and_delete_safely() {
    let temp_dir = std::env::temp_dir().join(format!(
        "dw_pack_test_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let pack_file = temp_dir
        .join("Node Presets")
        .join("TikTok Pack")
        .join("neon_shake.preset.json");
    let doc = NodeGraphDoc {
        nodes: vec![
            NodeEntry {
                id: 0,
                pos: [0.0, 0.0],
                node: DarkNode::VideoInput { track_name: "Auto".to_string() },
                custom_title: None,
            },
            NodeEntry { id: 1, pos: [250.0, 0.0], node: DarkNode::Output, custom_title: None },
        ],
        wires: vec![NodeWire { out_node: 0, out_pin: 0, in_node: 1, in_pin: 0 }],
        groups: Vec::new(),
    
            keyframes: Default::default(),};
    let preset = NodeGraphPresetDoc::new("Neon Shake", "Transform & Motion", "TikTok pack item", doc);
    preset.save_to_file(&pack_file).expect("write pack preset");

    let mut session = Session::default();
    session.presets.set_dir(&temp_dir);
    let app = FilmcraftApp::new(session);
    let mut h = Harness::builder()
        .with_size(vec2(800.0, 600.0))
        .allow_missing_glyphs()
        .build_eframe(move |_| app);
    h.run_steps(1);

    let ctx = h.ctx.clone();
    let entries = node_graph_browser::collect_all_presets(h.state_mut(), &ctx);
    let found = entries
        .iter()
        .find(|e| e.id == "user:TikTok Pack/neon_shake.preset.json")
        .expect("nested TikTok Pack preset must be discovered");
    assert_eq!(found.pack, "TikTok Pack");
    assert!(found.matches_query("tiktok"));

    assert!(node_graph_presets::delete_user_preset_by_id(
        h.state_mut(),
        &ctx,
        "user:../escape.preset.json"
    )
    .is_err());
    node_graph_presets::delete_user_preset_by_id(
        h.state_mut(),
        &ctx,
        "user:TikTok Pack/neon_shake.preset.json",
    )
    .expect("delete nested pack preset");
    assert!(!pack_file.exists());
    let _ = std::fs::remove_dir_all(&temp_dir);
}
