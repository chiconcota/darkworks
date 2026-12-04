use super::*;

#[test]
fn keyer_legacy_4_field_json_deserializes_with_defaults() {
    let legacy = r#"{"Keyer":{"key_color":[0.0,1.0,0.0],"similarity":0.4,"smoothness":0.2,"spill_suppress":0.8}}"#;
    let node: DarkNode = serde_json::from_str(legacy).expect("legacy Keyer JSON must deserialize");
    match node {
        DarkNode::Keyer {
            key_color,
            similarity,
            smoothness,
            spill_suppress,
            mode,
            output,
            pedestal,
            highlight,
            shadow,
            choke,
            soften,
            matte_contrast,
            invert_matte,
            desaturate,
            spill_luma,
            luma_threshold,
            luma_cutoff,
        } => {
            assert_eq!(key_color, [0.0, 1.0, 0.0]);
            assert!((similarity - 0.4).abs() < 1e-6);
            assert!((smoothness - 0.2).abs() < 1e-6);
            assert!((spill_suppress - 0.8).abs() < 1e-6);
            assert_eq!(mode, KeyerMode::ChromaKey);
            assert_eq!(output, KeyerOutput::Composite);
            assert!((pedestal - 0.10).abs() < 1e-6);
            assert!((highlight - 0.10).abs() < 1e-6);
            assert!((shadow - 0.50).abs() < 1e-6);
            assert_eq!(choke, 0.0);
            assert_eq!(soften, 0.0);
            assert_eq!(matte_contrast, 0.0);
            assert!(!invert_matte);
            assert!((desaturate - 0.25).abs() < 1e-6);
            assert!((spill_luma - 0.50).abs() < 1e-6);
            assert!((luma_threshold - 0.15).abs() < 1e-6);
            assert!((luma_cutoff - 0.10).abs() < 1e-6);
        }
        other => panic!("unexpected node: {other:?}"),
    }
}

#[test]
fn audio_reactor_legacy_json_deserializes_with_defaults() {
    let legacy = r#"{"AudioReactor":{"band":"Bass","multiplier":1.5,"smooth":0.2,"vec2_axis":[10.0,0.0],"track_name":"A1"}}"#;
    let node: DarkNode =
        serde_json::from_str(legacy).expect("legacy AudioReactor JSON must deserialize");
    match node {
        DarkNode::AudioReactor {
            threshold,
            offset,
            decay,
            shake,
            ..
        } => {
            assert_eq!(threshold, 0.0);
            assert_eq!(offset, 0.0);
            assert_eq!(decay, 0.0);
            assert!(!shake);
        }
        other => panic!("unexpected node: {other:?}"),
    }
}

#[test]
fn tier_b_legacy_nodes_deserialize_with_defaults() {
    let legacy_crop = r#"{"CropMask":{"top":0.1,"bottom":0.0,"left":0.0,"right":0.0,"feather":4.0}}"#;
    let crop: DarkNode = serde_json::from_str(legacy_crop).expect("legacy CropMask JSON");
    match crop {
        DarkNode::CropMask {
            corner_radius,
            alpha_opacity,
            invert_alpha,
            mask_only,
            ..
        } => {
            assert_eq!(corner_radius, 0.0);
            assert!((alpha_opacity - 1.0).abs() < 1e-6);
            assert!(!invert_alpha);
            assert!(!mask_only);
        }
        other => panic!("unexpected crop: {other:?}"),
    }

    let legacy_distort = r#"{"DistortLens":{"distort_type":"Vignette","intensity":0.5,"radius":0.6,"center":[0.5,0.5]}}"#;
    let distort: DarkNode = serde_json::from_str(legacy_distort).expect("legacy DistortLens JSON");
    match distort {
        DarkNode::DistortLens { color, angle_deg, secondary, .. } => {
            assert_eq!(color, [1.0, 1.0, 1.0, 1.0]);
            assert_eq!(angle_deg, 0.0);
            assert!(!secondary);
        }
        other => panic!("unexpected distort: {other:?}"),
    }

    let legacy_tr = r#"{"Transition":{"transition_type":"CrossDissolve","progress":0.5,"feather":0.1}}"#;
    let tr: DarkNode = serde_json::from_str(legacy_tr).expect("legacy Transition JSON");
    match tr {
        DarkNode::Transition { color, center, seed, .. } => {
            assert_eq!(color, [0.0, 0.0, 0.0, 1.0]);
            assert_eq!(center, [0.5, 0.5]);
            assert!((seed - 1.0).abs() < 1e-6);
        }
        other => panic!("unexpected tr: {other:?}"),
    }

    assert_eq!(TransitionType::ALL.len(), 49);
}
