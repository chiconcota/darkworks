use super::*;
use crate::evaluator::DagEvaluator;
use crate::node::{BlurType, ShapeType};

#[test]
fn preset_doc_roundtrip_preserves_wires_positions_and_groups() {
    let doc = NodeGraphDoc {
        nodes: vec![
            NodeEntry {
                id: 0,
                pos: [40.0, 80.0],
                node: DarkNode::VideoInput {
                    track_name: "V1".to_string(),
                },
                custom_title: Some("Clip Nguồn".to_string()),
            },
            NodeEntry {
                id: 1,
                pos: [320.0, 80.0],
                node: DarkNode::default_blur(BlurType::Gaussian, 12.0, 0.0, 1.0),
                custom_title: None,
            },
            NodeEntry {
                id: 2,
                pos: [600.0, 80.0],
                node: DarkNode::Output,
                custom_title: None,
            },
        ],
        wires: vec![
            NodeWire {
                out_node: 0,
                out_pin: 0,
                in_node: 1,
                in_pin: 0,
            },
            NodeWire {
                out_node: 1,
                out_pin: 0,
                in_node: 2,
                in_pin: 0,
            },
        ],
        keyframes: Default::default(),
        groups: vec![VisualGroupDoc {
            id: 1,
            title: "My Glow".to_string(),
            min: [20.0, 40.0],
            max: [540.0, 260.0],
            color_rgba: [30, 144, 255, 35],
            is_locked: false,
        }],
    };

    let preset = NodeGraphPresetDoc::new("Soft Blur", "Blur", "Test description", doc.clone());
    let json = preset.to_json_string().expect("serialize");
    let parsed = NodeGraphPresetDoc::from_json_str(&json).expect("deserialize");
    assert_eq!(parsed.name, "Soft Blur");
    assert_eq!(parsed.category, "Blur");
    assert_eq!(parsed.graph, doc);
}

#[test]
fn preset_doc_loads_legacy_format_without_wires() {
    let legacy_json = r#"{
        "name": "Legacy Preset",
        "version": "1.0.0",
        "description": "Old format",
        "nodes": [
            { "VideoInput": { "track_name": "V1" } },
            "Output"
        ],
        "groups": []
    }"#;
    let parsed = NodeGraphPresetDoc::from_json_str(legacy_json).expect("legacy parse");
    assert_eq!(parsed.name, "Legacy Preset");
    assert_eq!(parsed.graph.nodes.len(), 2);
    assert!(parsed.graph.wires.is_empty());
}

#[test]
fn chain_node_graphs_connects_filter_preset_and_overlay_preset() {
    let base = NodeGraphDoc {
        nodes: vec![
            NodeEntry {
                id: 0,
                pos: [0.0, 0.0],
                node: DarkNode::VideoInput {
                    track_name: "V1".to_string(),
                },
                custom_title: None,
            },
            NodeEntry {
                id: 1,
                pos: [240.0, 0.0],
                node: {
                    let mut n = DarkNode::default_color_grade();
                    if let DarkNode::ColorGrade { exposure, contrast, saturation, .. } = &mut n {
                        *exposure = 0.4;
                        *contrast = 1.1;
                        *saturation = 1.2;
                    }
                    n
                },
                custom_title: None,
            },
            NodeEntry {
                id: 2,
                pos: [480.0, 0.0],
                node: DarkNode::Output,
                custom_title: None,
            },
        ],
        wires: vec![
            NodeWire { out_node: 0, out_pin: 0, in_node: 1, in_pin: 0 },
            NodeWire { out_node: 1, out_pin: 0, in_node: 2, in_pin: 0 },
        ],
        keyframes: Default::default(),
        groups: Vec::new(),
    };

    // Case A: Filter preset with VideoInput -> Blur -> Output
    let filter_preset = NodeGraphDoc {
        nodes: vec![
            NodeEntry {
                id: 0,
                pos: [0.0, 0.0],
                node: DarkNode::VideoInput {
                    track_name: "V1".to_string(),
                },
                custom_title: None,
            },
            NodeEntry {
                id: 1,
                pos: [240.0, 0.0],
                node: DarkNode::default_blur(BlurType::BokehBloom, 20.0, 0.0, 1.5),
                custom_title: None,
            },
            NodeEntry {
                id: 2,
                pos: [480.0, 0.0],
                node: DarkNode::Output,
                custom_title: None,
            },
        ],
        wires: vec![
            NodeWire { out_node: 0, out_pin: 0, in_node: 1, in_pin: 0 },
            NodeWire { out_node: 1, out_pin: 0, in_node: 2, in_pin: 0 },
        ],
        keyframes: Default::default(),
        groups: Vec::new(),
    };

    let chained = chain_node_graphs_with_label(&base, &filter_preset, Some("Bokeh Glow"));
    let plan = DagEvaluator::build_execution_plan(&chained).expect("chained DAG valid");
    assert!(plan.steps.len() >= 4);
    assert_eq!(
        chained.nodes.iter().filter(|n| matches!(n.node, DarkNode::Output)).count(),
        1
    );
    // ColorGrade (id 1) phải nối sang BlurSharpen (id 1 + 3 = 4)
    assert!(chained.wires.iter().any(|w| w.out_node == 1 && w.in_node == 4));
    assert_eq!(chained.groups.len(), 1);
    assert_eq!(chained.groups[0].title, "Bokeh Glow");

    // Case B: Overlay preset without VideoInput
    let overlay = NodeGraphDoc {
        nodes: vec![
            NodeEntry {
                id: 0,
                pos: [0.0, 0.0],
                node: DarkNode::default_shape(
                    ShapeType::RoundedRectangle,
                    [800.0, 80.0],
                    8.0,
                    [0.0, 0.8, 1.0, 1.0],
                ),
                custom_title: None,
            },
            NodeEntry {
                id: 1,
                pos: [240.0, 0.0],
                node: DarkNode::Output,
                custom_title: None,
            },
        ],
        wires: vec![NodeWire { out_node: 0, out_pin: 0, in_node: 1, in_pin: 0 }],
        keyframes: Default::default(),
        groups: Vec::new(),
    };
    let chained_overlay = chain_node_graphs(&base, &overlay);
    DagEvaluator::build_execution_plan(&chained_overlay).expect("chained overlay DAG valid");
    assert!(chained_overlay.nodes.iter().any(|n| matches!(n.node, DarkNode::Blend { .. })));

    let wrapped = ensure_preset_visual_group(&filter_preset, "Boost Vibrance", 0);
    assert_eq!(wrapped.groups.len(), 1);
    assert_eq!(wrapped.groups[0].title, "Boost Vibrance");
}
