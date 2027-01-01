//! Unit tests cho `darkworks-workflow-core` (serde, thao tác doc, validate, preset builtin).

use crate::ActionScope;
use crate::doc::{WorkflowDoc, WorkflowNodeEntry, WorkflowWire};
use crate::evaluator::{WorkflowError, kahn_order, validate_workflow};
use crate::node::{RangeEditMode, WorkflowCategory, WorkflowNode};
use crate::preset::{
    PresetError, WORKFLOW_FILE_FORMAT, WORKFLOW_SCHEMA_VERSION, WorkflowPreset, builtin_workflow,
    builtin_workflows, ensure_workflow_extension, sanitize_workflow_filename,
};
use crate::sockets::WorkflowSocketType;

fn silence() -> WorkflowNode {
    WorkflowNode::SilenceDetector {
        threshold_db: -40.0,
        min_silence_sec: 0.5,
        padding_sec: 0.1,
    }
}

fn cut(mode: RangeEditMode) -> WorkflowNode {
    WorkflowNode::CutRanges { mode }
}

fn fx(preset_id: &str) -> WorkflowNode {
    WorkflowNode::FxPreset {
        preset_id: preset_id.to_string(),
    }
}

fn timeline(scope: ActionScope) -> WorkflowNode {
    WorkflowNode::TimelineSource { scope }
}

fn entry(id: usize, node: WorkflowNode) -> WorkflowNodeEntry {
    WorkflowNodeEntry {
        id,
        pos: [0.0, 0.0],
        node,
        custom_title: None,
    }
}

fn wire(out_node: usize, out_pin: usize, in_node: usize, in_pin: usize) -> WorkflowWire {
    WorkflowWire {
        out_node,
        out_pin,
        in_node,
        in_pin,
    }
}

fn doc_with(nodes: Vec<(usize, WorkflowNode)>, wires: Vec<WorkflowWire>) -> WorkflowDoc {
    WorkflowDoc {
        nodes: nodes
            .into_iter()
            .map(|(id, node)| entry(id, node))
            .collect(),
        wires,
    }
}

fn read_audio_doc() -> WorkflowDoc {
    let nodes = vec![
        (0, WorkflowNode::ReadAudio),
        (1, silence()),
        (2, cut(RangeEditMode::RippleDelete)),
    ];
    doc_with(nodes, vec![wire(0, 0, 1, 0), wire(1, 0, 2, 1)])
}

#[test]
fn socket_labels_and_colors_match_contract() {
    use WorkflowSocketType::{AudioBuffer, ClipRef, FxPreset, TimeRanges, Transcript, Trigger};
    assert_eq!(WorkflowSocketType::ALL.len(), 6);
    let expected = [
        (ClipRef, "Clips", [255, 170, 60]),
        (TimeRanges, "Time Ranges", [90, 200, 250]),
        (AudioBuffer, "Audio", [120, 230, 140]),
        (Transcript, "Transcript", [200, 140, 255]),
        (FxPreset, "FX Preset", [250, 120, 190]),
        (Trigger, "Trigger", [200, 200, 200]),
    ];
    for (ty, label, rgb) in expected {
        assert_eq!(ty.label(), label);
        assert_eq!(ty.color_rgb(), rgb);
    }
}

#[test]
fn node_pin_table_and_categories() {
    let source = timeline(ActionScope::MarkedInOut);
    assert!(source.inputs().is_empty());
    assert_eq!(source.outputs()[0].ty, WorkflowSocketType::ClipRef);
    assert_eq!(source.category(), WorkflowCategory::Reader);
    assert!(!source.is_writer());

    let detect = silence();
    assert_eq!(detect.inputs().len(), 1);
    assert_eq!(detect.inputs()[0].ty, WorkflowSocketType::AudioBuffer);
    assert!(!detect.inputs()[0].optional);
    assert_eq!(detect.outputs()[0].ty, WorkflowSocketType::TimeRanges);
    assert_eq!(detect.category(), WorkflowCategory::Processor);
    assert!(!detect.is_writer());

    let ripple = cut(RangeEditMode::Lift);
    assert_eq!(ripple.inputs().len(), 2);
    assert!(ripple.inputs()[0].optional);
    assert_eq!(ripple.inputs()[0].ty, WorkflowSocketType::ClipRef);
    assert!(!ripple.inputs()[1].optional);
    assert_eq!(ripple.inputs()[1].ty, WorkflowSocketType::TimeRanges);
    assert!(ripple.outputs().is_empty());
    assert_eq!(ripple.category(), WorkflowCategory::Writer);
    assert!(ripple.is_writer());

    let apply = WorkflowNode::ApplyFxPreset { chain: true };
    assert_eq!(apply.inputs().len(), 2);
    assert_eq!(apply.inputs()[0].ty, WorkflowSocketType::ClipRef);
    assert_eq!(apply.inputs()[1].ty, WorkflowSocketType::FxPreset);
    assert!(apply.is_writer());

    let markers = WorkflowNode::AddMarkers {
        name: "M".to_string(),
    };
    assert_eq!(markers.inputs().len(), 2);
    assert!(markers.inputs()[0].optional);
    assert!(markers.inputs()[1].optional);

    assert_eq!(WorkflowCategory::Reader.label(), "Reader");
    assert_eq!(WorkflowCategory::Processor.label(), "Processor");
    assert_eq!(WorkflowCategory::Writer.label(), "Writer");
}

#[test]
fn palette_defaults_and_labels() {
    let palette = WorkflowNode::palette();
    assert_eq!(palette.len(), 13);
    assert_eq!(palette[0], timeline(ActionScope::MarkedInOut));
    assert_eq!(palette[1], WorkflowNode::ReadAudio);
    assert_eq!(palette[2], fx(""));
    assert_eq!(palette[3], silence());
    assert_eq!(palette[4], cut(RangeEditMode::RippleDelete));
    assert_eq!(palette[5], WorkflowNode::SplitAtRanges);
    assert_eq!(palette[6], WorkflowNode::CloseGaps);
    assert_eq!(palette[7], WorkflowNode::ApplyFxPreset { chain: true });
    assert_eq!(palette[8], WorkflowNode::ClearClipFx);
    assert_eq!(
        palette[9],
        WorkflowNode::AddOverlayFxClip {
            name: "Workflow FX".to_string(),
            duration_sec: 5.0
        }
    );
    assert_eq!(
        palette[10],
        WorkflowNode::AddTextClip {
            text: "Text".to_string(),
            start_sec: 0.0,
            duration_sec: 5.0
        }
    );
    assert_eq!(
        palette[11],
        WorkflowNode::AddMarkers {
            name: "Workflow".to_string()
        }
    );
    assert_eq!(
        palette[12],
        WorkflowNode::BatchClipProps {
            enabled: Some(true),
            speed: None,
            name: None,
            gain_db: None
        }
    );
    for node in &palette {
        assert!(!node.title().is_empty());
        assert!(!node.summary().is_empty());
    }
}

#[test]
fn serde_unit_variant_and_doc_roundtrip() {
    assert_eq!(
        serde_json::to_string(&WorkflowNode::ReadAudio).unwrap(),
        "\"ReadAudio\""
    );
    for node in WorkflowNode::palette() {
        let json = serde_json::to_string(&node).unwrap();
        let back: WorkflowNode = serde_json::from_str(&json).unwrap();
        assert_eq!(back, node);
    }

    let doc = read_audio_doc();
    let json = serde_json::to_string(&doc).unwrap();
    assert!(!json.contains("\"custom_title\""));
    let back: WorkflowDoc = serde_json::from_str(&json).unwrap();
    assert_eq!(back, doc);

    let minimal: WorkflowDoc =
        serde_json::from_str(r#"{"nodes":[{"id":0,"node":"ReadAudio"}]}"#).unwrap();
    assert_eq!(minimal.nodes[0].pos, [0.0, 0.0]);
    assert!(minimal.wires.is_empty());
}

#[test]
fn doc_helpers_add_remove_and_query() {
    let mut doc = WorkflowDoc::new();
    assert!(doc.is_empty());
    assert_eq!(doc.next_node_id(), 0);

    assert_eq!(doc.add_node(WorkflowNode::ReadAudio, [10.0, 20.0]), 0);
    assert_eq!(doc.add_node(silence(), [30.0, 40.0]), 1);
    assert_eq!(
        doc.add_node(cut(RangeEditMode::RippleDelete), [50.0, 60.0]),
        2
    );
    assert_eq!(doc.next_node_id(), 3);
    assert!(!doc.is_empty());

    doc.connect(0, 0, 1, 0).unwrap();
    doc.connect(1, 0, 2, 1).unwrap();
    assert_eq!(doc.source_for_pin(1, 0), Some((0, 0)));
    assert_eq!(doc.incoming_wires(2), vec![wire(1, 0, 2, 1)]);
    assert_eq!(doc.node(1).map(|n| n.pos), Some([30.0, 40.0]));
    doc.node_mut(1).unwrap().custom_title = Some("Detector".to_string());
    assert_eq!(
        doc.node(1).unwrap().custom_title.as_deref(),
        Some("Detector")
    );

    assert!(doc.disconnect(1, 0, 2, 1));
    assert!(!doc.disconnect(1, 0, 2, 1));
    assert_eq!(doc.source_for_pin(2, 1), None);

    doc.connect(1, 0, 2, 1).unwrap();
    assert!(doc.remove_node(1));
    assert!(!doc.remove_node(1));
    assert!(doc.node(1).is_none());
    assert!(doc.wires.is_empty());
}

#[test]
fn connect_replaces_existing_wire_and_validates() {
    let nodes = vec![
        (0, WorkflowNode::ReadAudio),
        (1, WorkflowNode::ReadAudio),
        (2, silence()),
        (3, cut(RangeEditMode::RippleDelete)),
    ];
    let mut doc = doc_with(nodes, Vec::new());
    doc.connect(0, 0, 2, 0).unwrap();
    doc.connect(1, 0, 2, 0).unwrap();
    assert_eq!(doc.wires.len(), 1);
    assert_eq!(doc.source_for_pin(2, 0), Some((1, 0)));

    assert_eq!(doc.connect(9, 0, 2, 0), Err(WorkflowError::UnknownNode(9)));
    assert_eq!(doc.connect(0, 0, 9, 0), Err(WorkflowError::UnknownNode(9)));
    assert_eq!(
        doc.connect(0, 4, 2, 0),
        Err(WorkflowError::UnknownPin {
            node: 0,
            pin: 4,
            dir: "output"
        })
    );
    assert_eq!(
        doc.connect(0, 0, 3, 3),
        Err(WorkflowError::UnknownPin {
            node: 3,
            pin: 3,
            dir: "input"
        })
    );
    assert_eq!(
        doc.connect(0, 0, 3, 1),
        Err(WorkflowError::TypeMismatch {
            out_node: 0,
            out_pin: 0,
            in_node: 3,
            in_pin: 1,
            out_ty: WorkflowSocketType::AudioBuffer,
            in_ty: WorkflowSocketType::TimeRanges,
        })
    );
    assert_eq!(doc.connect(2, 0, 2, 0), Err(WorkflowError::SelfLoop));
    assert_eq!(doc.wires.len(), 1);
}

#[test]
fn validate_ok_for_hand_built_doc() {
    let plan = validate_workflow(&read_audio_doc()).unwrap();
    assert_eq!(plan.order, vec![0, 1, 2]);
}

#[test]
fn validate_rejects_empty_and_duplicate_ids() {
    assert_eq!(
        validate_workflow(&WorkflowDoc::new()),
        Err(WorkflowError::Empty)
    );
    let doc = doc_with(
        vec![(1, WorkflowNode::ReadAudio), (1, WorkflowNode::CloseGaps)],
        vec![],
    );
    assert_eq!(
        validate_workflow(&doc),
        Err(WorkflowError::DuplicateNodeId(1))
    );
}

#[test]
fn validate_rejects_unknown_node_and_pin() {
    let out = doc_with(vec![(0, WorkflowNode::CloseGaps)], vec![wire(7, 0, 0, 0)]);
    assert_eq!(validate_workflow(&out), Err(WorkflowError::UnknownNode(7)));

    let inn = doc_with(vec![(0, WorkflowNode::CloseGaps)], vec![wire(0, 0, 7, 0)]);
    assert_eq!(validate_workflow(&inn), Err(WorkflowError::UnknownNode(7)));

    let nodes = vec![(0, WorkflowNode::ReadAudio), (1, WorkflowNode::CloseGaps)];
    let bad_out = doc_with(nodes.clone(), vec![wire(0, 3, 1, 0)]);
    assert_eq!(
        validate_workflow(&bad_out),
        Err(WorkflowError::UnknownPin {
            node: 0,
            pin: 3,
            dir: "output"
        })
    );

    let bad_in = doc_with(
        vec![
            (0, WorkflowNode::ReadAudio),
            (1, cut(RangeEditMode::RippleDelete)),
        ],
        vec![wire(0, 0, 1, 5)],
    );
    assert_eq!(
        validate_workflow(&bad_in),
        Err(WorkflowError::UnknownPin {
            node: 1,
            pin: 5,
            dir: "input"
        })
    );
}

#[test]
fn validate_rejects_type_mismatch() {
    let doc = doc_with(
        vec![(0, WorkflowNode::ReadAudio), (1, cut(RangeEditMode::Lift))],
        vec![wire(0, 0, 1, 1)],
    );
    assert_eq!(
        validate_workflow(&doc),
        Err(WorkflowError::TypeMismatch {
            out_node: 0,
            out_pin: 0,
            in_node: 1,
            in_pin: 1,
            out_ty: WorkflowSocketType::AudioBuffer,
            in_ty: WorkflowSocketType::TimeRanges,
        })
    );
}

#[test]
fn validate_rejects_duplicate_input() {
    let nodes = vec![
        (0, WorkflowNode::ReadAudio),
        (1, silence()),
        (2, WorkflowNode::ReadAudio),
        (3, silence()),
        (4, cut(RangeEditMode::RippleDelete)),
    ];
    let wires = vec![
        wire(0, 0, 1, 0),
        wire(2, 0, 3, 0),
        wire(1, 0, 4, 1),
        wire(3, 0, 4, 1),
    ];
    assert_eq!(
        validate_workflow(&doc_with(nodes, wires)),
        Err(WorkflowError::DuplicateInput { node: 4, pin: 1 })
    );
}

#[test]
fn validate_rejects_missing_required_input() {
    let cut_only = doc_with(vec![(0, cut(RangeEditMode::RippleDelete))], vec![]);
    assert_eq!(
        validate_workflow(&cut_only),
        Err(WorkflowError::MissingInput {
            node: 0,
            pin: 1,
            name: "Ranges"
        })
    );
    let detect_only = doc_with(vec![(0, silence())], vec![]);
    assert_eq!(
        validate_workflow(&detect_only),
        Err(WorkflowError::MissingInput {
            node: 0,
            pin: 0,
            name: "Audio"
        })
    );
}

#[test]
fn validate_rejects_no_writer() {
    let readers = doc_with(vec![(0, WorkflowNode::ReadAudio), (1, fx(""))], vec![]);
    assert_eq!(validate_workflow(&readers), Err(WorkflowError::NoWriter));

    let chain = doc_with(
        vec![(0, WorkflowNode::ReadAudio), (1, silence())],
        vec![wire(0, 0, 1, 0)],
    );
    assert_eq!(validate_workflow(&chain), Err(WorkflowError::NoWriter));
}

#[test]
fn kahn_order_detects_cycles_and_is_stable_by_id() {
    assert_eq!(kahn_order(vec![1, 2, 3], &[(1, 2), (2, 3), (3, 1)]), None);
    assert_eq!(kahn_order(vec![0, 1], &[(0, 0), (0, 1)]), None);
    assert_eq!(kahn_order(vec![3, 1, 2], &[(3, 1)]), Some(vec![2, 3, 1]));
    assert_eq!(kahn_order(vec![], &[]), Some(vec![]));

    // With the current node catalog no type-valid wire cycle is constructible, so the
    // validator rejects a looping doc before Kahn; assert it is still rejected.
    let loop_doc = doc_with(vec![(0, silence())], vec![wire(0, 0, 0, 0)]);
    assert!(validate_workflow(&loop_doc).is_err());
}

#[test]
fn validate_plan_is_deterministic_across_branches() {
    let nodes = vec![
        (5, timeline(ActionScope::SelectedClips)),
        (2, fx("color.boost_vibrance")),
        (7, WorkflowNode::ApplyFxPreset { chain: true }),
        (1, WorkflowNode::CloseGaps),
    ];
    let doc = doc_with(nodes, vec![wire(5, 0, 7, 0), wire(2, 0, 7, 1)]);
    assert_eq!(validate_workflow(&doc).unwrap().order, vec![1, 2, 5, 7]);
}

#[test]
fn preset_from_json_checks_format_and_version() {
    let base = r#"{"format":"darkworks.workflow","version":1,"id":"x","name":"X","doc":{"nodes":[{"id":0,"node":"CloseGaps"}],"wires":[]}}"#;
    let preset = WorkflowPreset::from_json(base).unwrap();
    assert_eq!(preset.format, WORKFLOW_FILE_FORMAT);
    assert_eq!(preset.version, WORKFLOW_SCHEMA_VERSION);
    assert_eq!(preset.id, "x");

    let wrong_format = r#"{"format":"other.format","version":1,"name":"X","doc":{"nodes":[]}}"#;
    assert!(matches!(
        WorkflowPreset::from_json(wrong_format),
        Err(PresetError::Format(_))
    ));
    let wrong_version =
        r#"{"format":"darkworks.workflow","version":2,"name":"X","doc":{"nodes":[]}}"#;
    assert!(matches!(
        WorkflowPreset::from_json(wrong_version),
        Err(PresetError::Format(_))
    ));
    let zero_version =
        r#"{"format":"darkworks.workflow","version":0,"name":"X","doc":{"nodes":[]}}"#;
    assert!(matches!(
        WorkflowPreset::from_json(zero_version),
        Err(PresetError::Format(_))
    ));

    let defaults = WorkflowPreset::from_json(r#"{"name":"Defaults","doc":{"nodes":[]}}"#).unwrap();
    assert_eq!(defaults.format, WORKFLOW_FILE_FORMAT);
    assert_eq!(defaults.version, WORKFLOW_SCHEMA_VERSION);
    assert!(defaults.id.is_empty());
    assert!(defaults.description.is_empty());
    assert_eq!(defaults.validate(), Err(WorkflowError::Empty));

    assert!(matches!(
        WorkflowPreset::from_json("not json"),
        Err(PresetError::Json(_))
    ));
    let missing = std::path::Path::new("/nonexistent/x.workflow.json");
    assert!(matches!(
        WorkflowPreset::from_file(missing),
        Err(PresetError::Io(_))
    ));
}

#[test]
fn preset_roundtrip_and_validate() {
    let mut preset = WorkflowPreset::new("my_flow", "My Flow", read_audio_doc());
    preset.description = "desc".to_string();
    let json = preset.to_json_pretty();
    assert!(json.contains(WORKFLOW_FILE_FORMAT));
    let back = WorkflowPreset::from_json(&json).unwrap();
    assert_eq!(back, preset);
    assert_eq!(back.validate().unwrap().order, vec![0, 1, 2]);
}

#[test]
fn extension_and_sanitize_helpers() {
    assert_eq!(ensure_workflow_extension("foo"), "foo.workflow.json");
    assert_eq!(ensure_workflow_extension("foo.json"), "foo.workflow.json");
    assert_eq!(
        ensure_workflow_extension("foo.workflow.json"),
        "foo.workflow.json"
    );
    assert_eq!(
        ensure_workflow_extension("FOO.WORKFLOW.JSON"),
        "FOO.WORKFLOW.JSON"
    );
    assert_eq!(ensure_workflow_extension("foo."), "foo.workflow.json");

    assert_eq!(
        sanitize_workflow_filename("My Workflow!"),
        "my-workflow.workflow.json"
    );
    assert_eq!(
        sanitize_workflow_filename("  "),
        "custom_workflow.workflow.json"
    );
    assert_eq!(sanitize_workflow_filename("a/b\\c"), "a-b-c.workflow.json");
    assert_eq!(
        sanitize_workflow_filename("auto_cut_silence"),
        "auto_cut_silence.workflow.json"
    );
    let slug = sanitize_workflow_filename("Ünïcode / Tên Mới");
    let stem = slug.strip_suffix(".workflow.json").unwrap();
    assert!(!stem.is_empty());
    assert!(!stem.contains('/'));
    assert!(!stem.contains('\\'));
    assert!(
        stem.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    );
}

#[test]
fn builtin_assets_parse_and_validate() {
    let all = builtin_workflows();
    assert_eq!(all.len(), 4, "expected 4 builtin workflow assets");
    for preset in &all {
        assert_eq!(preset.format, WORKFLOW_FILE_FORMAT);
        assert_eq!(preset.version, WORKFLOW_SCHEMA_VERSION);
        assert!(!preset.id.is_empty());
        assert!(!preset.name.is_empty());
        let plan = preset.validate().unwrap();
        assert_eq!(plan.order.len(), preset.doc.nodes.len());
    }
    let mut ids: Vec<&str> = all.iter().map(|p| p.id.as_str()).collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        vec![
            "add_text_clip",
            "auto_cut_silence",
            "batch_apply_fx",
            "close_gaps"
        ]
    );

    let cut_silence = builtin_workflow("auto_cut_silence").unwrap();
    assert_eq!(cut_silence.name, "Auto Cut Silence");
    assert_eq!(cut_silence.validate().unwrap().order, vec![0, 1, 2]);
    assert_eq!(cut_silence.doc.nodes[0].node, WorkflowNode::ReadAudio);
    assert_eq!(cut_silence.doc.nodes[1].node, silence());
    assert_eq!(
        cut_silence.doc.nodes[2].node,
        cut(RangeEditMode::RippleDelete)
    );
    assert_eq!(
        cut_silence.doc.wires,
        vec![wire(0, 0, 1, 0), wire(1, 0, 2, 1)]
    );

    let close = builtin_workflow("close_gaps").unwrap();
    assert_eq!(close.name, "Close Gaps");
    assert_eq!(close.doc.nodes.len(), 1);
    assert_eq!(close.doc.nodes[0].node, WorkflowNode::CloseGaps);
    assert!(close.doc.wires.is_empty());

    let apply_fx = builtin_workflow("Batch Apply FX").unwrap();
    assert_eq!(apply_fx.id, "batch_apply_fx");
    assert_eq!(apply_fx.validate().unwrap().order, vec![0, 1, 2]);
    assert_eq!(
        apply_fx.doc.nodes[0].node,
        timeline(ActionScope::SelectedClips)
    );
    assert_eq!(apply_fx.doc.nodes[1].node, fx("color.boost_vibrance"));
    assert_eq!(
        apply_fx.doc.nodes[2].node,
        WorkflowNode::ApplyFxPreset { chain: true }
    );
    assert_eq!(apply_fx.doc.wires, vec![wire(0, 0, 2, 0), wire(1, 0, 2, 1)]);

    let text = builtin_workflow("add_text_clip").unwrap();
    assert_eq!(text.name, "Add Text Clip");
    assert_eq!(
        text.doc.nodes[0].node,
        WorkflowNode::AddTextClip {
            text: "Title".to_string(),
            start_sec: 0.0,
            duration_sec: 5.0
        }
    );
}

#[test]
fn builtin_workflow_lookup_by_id_name_and_stem() {
    let ids = [
        ("auto_cut_silence", "auto_cut_silence"),
        ("AUTO_CUT_SILENCE", "auto_cut_silence"),
        ("auto cut silence", "auto_cut_silence"),
        ("Close Gaps", "close_gaps"),
        ("batch_apply_fx", "batch_apply_fx"),
        ("add_text_clip", "add_text_clip"),
    ];
    for (query, expected) in ids {
        assert_eq!(
            builtin_workflow(query).map(|p| p.id),
            Some(expected.to_string())
        );
    }
    assert!(builtin_workflow("does_not_exist").is_none());
    assert!(builtin_workflow("").is_none());
    assert!(builtin_workflow("   ").is_none());
}
