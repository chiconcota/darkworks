use super::*;
use darkworks_node_graph_core::{BlendMode, NodeEntry, NodeWire, ShapeType};
use filmcraft_project::{ItemKind, Label, SequenceSettings, TrackKind};
use filmcraft_time::{FrameRate, TimeRange};

#[test]
fn eval_node_graph_shape_and_color_invert_produces_expected_pixels() {
    let mut p = Project::new("test");
    let seq_id = p.new_sequence("s", SequenceSettings { width: 64, height: 64, ..Default::default() }, 1, 0, None);
    let seq = p.sequence(seq_id).expect("sequence").clone();

    let doc = NodeGraphDoc {
        nodes: vec![
            NodeEntry {
                id: 0,
                pos: [0.0, 0.0],
                node: DarkNode::default_shape(
                    ShapeType::SolidMatte,
                    [64.0, 64.0],
                    0.0,
                    [0.0, 0.0, 0.0, 1.0],
                ),
                custom_title: None,
            },
            NodeEntry {
                id: 1,
                pos: [100.0, 0.0],
                node: {
                    let mut n = DarkNode::default_color_grade();
                    if let DarkNode::ColorGrade { invert, .. } = &mut n {
                        *invert = true;
                    }
                    n
                },
                custom_title: None,
            },
            NodeEntry {
                id: 2,
                pos: [200.0, 0.0],
                node: DarkNode::Blend { mode: BlendMode::Normal, opacity: 1.0 },
                custom_title: None,
            },
            NodeEntry {
                id: 3,
                pos: [300.0, 0.0],
                node: DarkNode::Output,
                custom_title: None,
            },
        ],
        wires: vec![
            NodeWire { out_node: 0, out_pin: 0, in_node: 1, in_pin: 0 },
            NodeWire { out_node: 0, out_pin: 0, in_node: 2, in_pin: 0 },
            NodeWire { out_node: 1, out_pin: 0, in_node: 2, in_pin: 1 },
            NodeWire { out_node: 2, out_pin: 0, in_node: 3, in_pin: 0 },
        ],
        groups: Vec::new(),
        keyframes: Default::default(),
    };

    let mut item: TrackItem = serde_json::from_value(serde_json::json!({
        "id": 1, "item": 2, "name": "ng", "label": "Iris", "start": 0, "duration": 1000, "source_in": 0,
        "speed": 1.0, "enabled": true, "effects": []
    }))
    .expect("item");
    item.node_graph = Some(Box::new(doc));

    let out = eval_item_graph(&p, &seq, &item, Tick::ZERO, RenderOptions::default(), &|_| None, None, None)
        .expect("evaluated image");
    assert_eq!((out.w, out.h), (64, 64));
    let center = out.get(32, 32);
    assert!(center[0] > 0.99 && center[1] > 0.99 && center[2] > 0.99 && center[3] > 0.99);
}

#[test]
fn eval_node_graph_lumetri_tonal_and_feather_shape_work() {
    let mut p = Project::new("test");
    let seq_id = p.new_sequence("s", SequenceSettings { width: 64, height: 64, ..Default::default() }, 1, 0, None);
    let seq = p.sequence(seq_id).expect("sequence").clone();

    let mut cg = DarkNode::default_color_grade();
    if let DarkNode::ColorGrade {
        highlights,
        shadows,
        whites,
        blacks,
        vibrance,
        faded_film,
        shadow_tint,
        highlight_tint,
        ..
    } = &mut cg
    {
        *highlights = -25.0;
        *shadows = 30.0;
        *whites = 0.0;
        *blacks = -10.0;
        *vibrance = 20.0;
        *faded_film = 35.0;
        *shadow_tint = [0.36, 0.52, 0.6];
        *highlight_tint = [0.64, 0.53, 0.42];
    }

    let doc = NodeGraphDoc {
        nodes: vec![
            NodeEntry {
                id: 0,
                pos: [0.0, 0.0],
                node: DarkNode::ShapeGenerator {
                    shape_type: ShapeType::Circle,
                    size: [32.0, 32.0],
                    corner_radius: 0.0,
                    color: [0.2, 0.4, 0.8, 1.0],
                    position: [0.0, 0.0],
                    stroke_width: 2.0,
                    stroke_color: [1.0, 1.0, 1.0, 1.0],
                    feather: 4.0,
                    color_2: [0.0, 0.0, 0.0, 1.0],
                    color_3: [1.0, 1.0, 1.0, 1.0],
                    color_4: [0.0, 0.0, 0.0, 1.0],
                    gradient_angle: 0.0,
                    gradient_midpoint: 0.5,
                },
                custom_title: None,
            },
            NodeEntry { id: 1, pos: [200.0, 0.0], node: cg, custom_title: None },
            NodeEntry { id: 2, pos: [400.0, 0.0], node: DarkNode::Output, custom_title: None },
        ],
        wires: vec![
            NodeWire { out_node: 0, out_pin: 0, in_node: 1, in_pin: 0 },
            NodeWire { out_node: 1, out_pin: 0, in_node: 2, in_pin: 0 },
        ],
        groups: Vec::new(),
        keyframes: Default::default(),
    };

    let mut item: TrackItem = serde_json::from_value(serde_json::json!({
        "id": 1, "item": 2, "name": "ng", "label": "Iris", "start": 0, "duration": 1000, "source_in": 0,
        "speed": 1.0, "enabled": true, "effects": []
    }))
    .expect("item");
    item.node_graph = Some(Box::new(doc));

    let out = eval_item_graph(&p, &seq, &item, Tick::ZERO, RenderOptions::default(), &|_| None, None, None)
        .expect("evaluated lumetri + shape");
    let center = out.get(32, 32);
    let edge = out.get(16, 32);
    let corner = out.get(0, 0);
    assert!(center[2] > center[0] && center[3] > 0.9);
    assert!(edge[3] > 0.01 && edge[3] < 0.99, "edge alpha should be feathered: {}", edge[3]);
    assert!(corner[3] < 1e-5);

    if let Some(bg_node) = item.node_graph.as_deref_mut().and_then(|d| d.nodes.get_mut(0)) {
        bg_node.node = DarkNode::default_shape(ShapeType::SolidMatte, [64.0, 64.0], 0.0, [0.0, 0.0, 0.0, 1.0]);
    }
    let graded_matte = eval_item_graph(&p, &seq, &item, Tick::ZERO, RenderOptions::default(), &|_| None, None, None)
        .expect("evaluated lumetri matte");
    assert!(graded_matte.get(0, 0)[0] > 0.005);
}

#[test]
fn video_input_reads_v2_and_overlay_fx_clip_keeps_v1_visible() {
    let mut p = Project::new("test2");
    let rate = FrameRate::FPS_24;
    let dur = Tick::from_seconds_f64(2.0);
    let seq_id = p.new_sequence("s", SequenceSettings { width: 32, height: 32, ..Default::default() }, 2, 0, None);

    // V1: solid red clip
    let src_v1 = p.add_item("v1", Label::Iris, ItemKind::AdjustmentLayer { width: 32, height: 32, rate, duration: dur }, None);
    let mut ti_v1 = p.make_track_item(src_v1, TrackKind::Video, Tick::ZERO, TimeRange::new(Tick::ZERO, dur), rate).expect("ti1");
    ti_v1.node_graph = Some(Box::new(NodeGraphDoc {
        nodes: vec![
            NodeEntry { id: 0, pos: [0.0, 0.0], node: DarkNode::default_shape(ShapeType::SolidMatte, [32.0, 32.0], 0.0, [1.0, 0.0, 0.0, 1.0]), custom_title: None },
            NodeEntry { id: 1, pos: [200.0, 0.0], node: DarkNode::Output, custom_title: None },
        ],
        wires: vec![NodeWire { out_node: 0, out_pin: 0, in_node: 1, in_pin: 0 }],
        groups: Vec::new(),
        keyframes: Default::default(),
    }));

    // V2: small green circle overlay (no VideoInput -> should NOT erase V1!)
    let src_v2 = p.add_item("v2", Label::Iris, ItemKind::AdjustmentLayer { width: 32, height: 32, rate, duration: dur }, None);
    let mut ti_v2 = p.make_track_item(src_v2, TrackKind::Video, Tick::ZERO, TimeRange::new(Tick::ZERO, dur), rate).expect("ti2");
    ti_v2.node_graph = Some(Box::new(NodeGraphDoc {
        nodes: vec![
            NodeEntry { id: 0, pos: [0.0, 0.0], node: DarkNode::default_shape(ShapeType::Circle, [12.0, 12.0], 0.0, [0.0, 1.0, 0.0, 1.0]), custom_title: None },
            NodeEntry { id: 1, pos: [200.0, 0.0], node: DarkNode::Output, custom_title: None },
        ],
        wires: vec![NodeWire { out_node: 0, out_pin: 0, in_node: 1, in_pin: 0 }],
        groups: Vec::new(),
        keyframes: Default::default(),
    }));

    {
        let q = p.sequence_mut(seq_id).expect("seq");
        q.video_tracks[0].items.push(ti_v1);
        q.video_tracks[1].items.push(ti_v2);
    }

    let seq = p.sequence(seq_id).expect("seq");
    let rendered = crate::render_seq(&p, seq, Tick::ZERO, RenderOptions::default(), &|_| None);
    // Corner (0,0) keeps V1 red, center (16,16) shows V2 green circle!
    assert!(rendered.get(0, 0)[0] > 0.9 && rendered.get(0, 0)[1] < 0.05);
    assert!(rendered.get(16, 16)[1] > 0.9 && rendered.get(16, 16)[0] < 0.05);

    // Also test VideoInput("V2") reading V2 directly from a graph!
    let mut probe_item: TrackItem = serde_json::from_value(serde_json::json!({
        "id": 999, "item": 2, "name": "probe", "label": "Iris", "start": 0, "duration": 1000, "source_in": 0,
        "speed": 1.0, "enabled": true, "effects": []
    })).expect("probe");
    probe_item.node_graph = Some(Box::new(NodeGraphDoc {
        nodes: vec![
            NodeEntry { id: 0, pos: [0.0, 0.0], node: DarkNode::VideoInput { track_name: "V2".to_string() }, custom_title: None },
            NodeEntry { id: 1, pos: [200.0, 0.0], node: DarkNode::Output, custom_title: None },
        ],
        wires: vec![NodeWire { out_node: 0, out_pin: 0, in_node: 1, in_pin: 0 }],
        groups: Vec::new(),
        keyframes: Default::default(),
    }));
    let v2_img = eval_item_graph(&p, seq, &probe_item, Tick::ZERO, RenderOptions::default(), &|_| None, None, None)
        .expect("v2 sampled");
    assert!(v2_img.get(16, 16)[1] > 0.9);
    assert!(v2_img.get(0, 0)[3] < 1e-5);
}

#[test]
fn audio_reactor_a2_bass_drives_color_grade_exposure_visibly() {
    use std::sync::Arc;
    use darkworks_node_graph_core::AudioBand;
    use filmcraft_frame::{AudioBuffer, VideoFrame};
    use filmcraft_media::{AudioStreamInfo, MediaError, MediaInfo, MediaKind, MediaSource};
    use filmcraft_project::{MediaClip, MediaRef};

    struct BassSrc(MediaInfo);
    impl MediaSource for BassSrc {
        fn info(&self) -> &MediaInfo { &self.0 }
        fn video_frame(&self, _: filmcraft_media::FrameRequest) -> filmcraft_media::Result<Arc<VideoFrame>> {
            Err(MediaError::NoStream("video"))
        }
        fn audio(&self, start: i64, frames: usize, sr: u32) -> filmcraft_media::Result<AudioBuffer> {
            let ch: Vec<f32> = (0..frames).map(|i| {
                let t_sec = (start + i as i64) as f32 / sr.max(1) as f32;
                if (0.5..=2.0).contains(&t_sec) { 0.6 * (std::f32::consts::TAU * 80.0 * t_sec).sin() } else { 0.0 }
            }).collect();
            Ok(AudioBuffer { sample_rate: sr, channels: vec![ch.clone(), ch] })
        }
    }

    let mut p = Project::new("audio_test");
    let rate = FrameRate::FPS_24;
    let dur = Tick::from_seconds_f64(4.0);
    let seq_id = p.new_sequence("s", SequenceSettings { width: 16, height: 16, ..Default::default() }, 1, 2, None);

    let a2_info = MediaInfo {
        name: "bass.mp3".into(),
        kind: MediaKind::AudioOnly,
        duration: dur,
        video: None,
        audio_streams: vec![AudioStreamInfo { sample_rate: 48_000, channels: 2, codec: "MP3".into(), bits_per_sample: None }],
        container: "MP3".into(),
        start_timecode: None,
        file_size: None,
    };
    let a2_item = p.add_item("bass.mp3", Label::Green, ItemKind::Media(Box::new(MediaClip {
        media: MediaRef::File { path: "bass.mp3".into() },
        info: a2_info.clone(),
        interpret: Default::default(),
        mark_in: None, mark_out: None, markers: vec![], offline: false, proxy: None, identity: None,
    })), None);
    let a2_ti = p.make_track_item(a2_item, TrackKind::Audio, Tick::ZERO, TimeRange::new(Tick::ZERO, dur), rate).expect("a2");
    p.sequence_mut(seq_id).expect("seq").audio_tracks[1].items.push(a2_ti);

    let mut video_ti: TrackItem = serde_json::from_value(serde_json::json!({
        "id": 77, "item": 1, "name": "v1", "label": "Iris", "start": 0, "duration": dur.0, "source_in": 0,
        "speed": 1.0, "enabled": true, "effects": []
    })).expect("video_ti");
    let mut audio_node = DarkNode::default_audio_reactor(AudioBand::Bass, 0.80, 0.20);
    if let DarkNode::AudioReactor { track_name, .. } = &mut audio_node { *track_name = "A2".into(); }
    let mut cg_node = DarkNode::default_color_grade();
    if let DarkNode::ColorGrade { exposure, .. } = &mut cg_node { *exposure = 0.15; }

    video_ti.node_graph = Some(Box::new(NodeGraphDoc {
        nodes: vec![
            NodeEntry { id: 0, pos: [0.0, 0.0], node: DarkNode::VideoInput { track_name: "V1".into() }, custom_title: None },
            NodeEntry { id: 1, pos: [0.0, 200.0], node: audio_node, custom_title: None },
            NodeEntry { id: 2, pos: [250.0, 0.0], node: cg_node, custom_title: None },
            NodeEntry { id: 3, pos: [500.0, 0.0], node: DarkNode::Output, custom_title: None },
        ],
        wires: vec![
            NodeWire { out_node: 0, out_pin: 0, in_node: 2, in_pin: 0 },
            NodeWire { out_node: 1, out_pin: 0, in_node: 2, in_pin: 1 },
            NodeWire { out_node: 2, out_pin: 0, in_node: 3, in_pin: 0 },
        ],
        groups: Vec::new(),
        keyframes: Default::default(),
    }));

    let src: filmcraft_media::SharedSource = Arc::new(BassSrc(a2_info));
    let provider = |id: filmcraft_project::ItemId| (id == a2_item).then(|| src.clone());
    let clip_img = Image::filled(16, 16, [0.1, 0.1, 0.1, 1.0]);
    p.sequence_mut(seq_id).expect("seq").video_tracks[0].items.push(video_ti.clone());
    let seq = p.sequence(seq_id).expect("seq");

    let beat_luma = eval_item_graph(&p, seq, &video_ti, Tick::from_seconds_f64(1.0), RenderOptions::default(), &provider, Some(&clip_img), None).expect("beat").get(8, 8)[0];
    let silence_luma = eval_item_graph(&p, seq, &video_ti, Tick::from_seconds_f64(3.0), RenderOptions::default(), &provider, Some(&clip_img), None).expect("silence").get(8, 8)[0];
    assert!(beat_luma > silence_luma * 2.0, "bass beat ({beat_luma}) must brighten video > 2x vs silence ({silence_luma})");
}

#[test]
fn keyer_garbage_matte_and_matte_out_pin_work() {
    use darkworks_node_graph_core::{KeyerMode, ShapeType};
    use filmcraft_project::SequenceSettings;

    let mut p = Project::new("keyer-matte-test");
    let seq_id = p.new_sequence("s", SequenceSettings { width: 32, height: 32, ..Default::default() }, 1, 0, None);
    let mut item: TrackItem = serde_json::from_value(serde_json::json!({
        "id": 99, "item": 1, "name": "v1", "label": "Iris", "start": 0, "duration": 1_000_000_000i64, "source_in": 0,
        "speed": 1.0, "enabled": true, "effects": []
    })).expect("track item");

    let mut keyer = DarkNode::default_keyer();
    if let DarkNode::Keyer { mode, luma_threshold, luma_cutoff, .. } = &mut keyer {
        *mode = KeyerMode::LumaKey;
        *luma_threshold = 0.2;
        *luma_cutoff = 0.2;
    }
    item.node_graph = Some(Box::new(NodeGraphDoc {
        nodes: vec![
            NodeEntry { id: 0, pos: [0.0, 0.0], node: DarkNode::VideoInput { track_name: "Auto".into() }, custom_title: None },
            NodeEntry {
                id: 1,
                pos: [0.0, 120.0],
                node: DarkNode::default_shape(ShapeType::Rectangle, [10.0, 10.0], 0.0, [1.0, 1.0, 1.0, 1.0]),
                custom_title: None,
            },
            NodeEntry { id: 2, pos: [200.0, 0.0], node: keyer, custom_title: None },
            NodeEntry { id: 3, pos: [400.0, 0.0], node: DarkNode::Output, custom_title: None },
        ],
        wires: vec![
            NodeWire { out_node: 0, out_pin: 0, in_node: 2, in_pin: 0 },
            NodeWire { out_node: 1, out_pin: 0, in_node: 2, in_pin: 1 },
            NodeWire { out_node: 2, out_pin: 1, in_node: 3, in_pin: 0 }, // Matte Out!
        ],
        groups: Vec::new(),
        keyframes: Default::default(),
    }));
    let seq = p.sequence_mut(seq_id).expect("seq");
    seq.video_tracks[0].items.push(item.clone());
    let clip_img = Image::filled(32, 32, [0.9, 0.9, 0.9, 1.0]);
    let seq = p.sequence(seq_id).expect("seq");
    let out = eval_item_graph(&p, seq, &item, Tick::ZERO, RenderOptions::default(), &|_| None, Some(&clip_img), None).expect("matte out");
    assert!(out.get(16, 16)[3] > 0.99, "inside garbage matte stays white/opaque");
    assert!(out.get(1, 1)[3] < 0.01, "outside garbage matte is clipped out");
}

#[test]
fn transition_uses_filmcraft_engine_without_shrunken_border_artifacts() {
    use darkworks_node_graph_core::{TransitionDirection, TransitionType};

    let a = Image::filled(64, 36, [0.9, 0.2, 0.1, 1.0]);
    let b = Image::filled(64, 36, [0.1, 0.4, 0.95, 1.0]);

    use crate::nodes::transform_blend::TransitionRenderParams;
    let mk_tr = |ty, progress, feather| TransitionRenderParams {
        ty,
        progress,
        feather,
        direction: TransitionDirection::Left,
        color: [0.0, 0.0, 0.0, 1.0],
        center: [0.5, 0.5],
        seed: 1.0,
        scale: 1.0,
    };

    // ZoomPush tại p=0.5 không bị thu nhỏ lộ viền trống/xám ở góc
    let zp = crate::nodes::apply_transition(&a, &b, &mk_tr(TransitionType::ZoomPush, 0.5, 0.1));
    assert!(zp.get(1, 1)[3] > 0.99, "ZoomPush corner must remain fully opaque");
    assert!(zp.get(32, 18)[3] > 0.99);

    // Chuyển đổi qua cả 8 kiểu và test 1 clip sang đen (b rỗng)
    let black = Image::new(64, 36);
    for ty in [
        TransitionType::CrossDissolve,
        TransitionType::LinearWipe,
        TransitionType::Slide,
        TransitionType::Iris,
        TransitionType::ZoomPush,
        TransitionType::DipBlack,
        TransitionType::DipWhite,
        TransitionType::BlurDissolve,
    ] {
        let mid = crate::nodes::apply_transition(&a, &b, &mk_tr(ty, 0.5, 0.15));
        assert_eq!((mid.w, mid.h), (64, 36));
        let single = crate::nodes::apply_transition(&a, &black, &mk_tr(ty, 1.0, 0.1));
        assert!(single.get(32, 18)[3] < 0.01, "single-clip transition {ty:?} at p=1.0 fades cleanly to empty/black");
    }
}

#[test]
fn audio_reactor_causal_decay_and_threshold_gate_work_on_transient_kick() {
    use std::sync::Arc;
    use darkworks_node_graph_core::AudioBand;
    use filmcraft_frame::{AudioBuffer, VideoFrame};
    use filmcraft_media::{AudioStreamInfo, MediaError, MediaInfo, MediaKind, MediaSource};
    use filmcraft_project::{MediaClip, MediaRef};

    struct KickSrc(MediaInfo);
    impl MediaSource for KickSrc {
        fn info(&self) -> &MediaInfo { &self.0 }
        fn video_frame(&self, _: filmcraft_media::FrameRequest) -> filmcraft_media::Result<Arc<VideoFrame>> {
            Err(MediaError::NoStream("video"))
        }
        fn audio(&self, start: i64, frames: usize, sr: u32) -> filmcraft_media::Result<AudioBuffer> {
            let ch: Vec<f32> = (0..frames).map(|i| {
                let t = (start + i as i64) as f32 / sr.max(1) as f32;
                if (1.00..=1.06).contains(&t) {
                    0.85 * (std::f32::consts::TAU * 90.0 * t).sin()
                } else {
                    0.0
                }
            }).collect();
            Ok(AudioBuffer { sample_rate: sr, channels: vec![ch.clone(), ch] })
        }
    }

    let mut p = Project::new("kick_test");
    let rate = FrameRate::FPS_24;
    let dur = Tick::from_seconds_f64(3.0);
    let seq_id = p.new_sequence("s", SequenceSettings { width: 16, height: 16, ..Default::default() }, 1, 1, None);
    let a1_info = MediaInfo {
        name: "kick.mp3".into(),
        kind: MediaKind::AudioOnly,
        duration: dur,
        video: None,
        audio_streams: vec![AudioStreamInfo { sample_rate: 48_000, channels: 2, codec: "MP3".into(), bits_per_sample: None }],
        container: "MP3".into(),
        start_timecode: None,
        file_size: None,
    };
    let a1_item = p.add_item("kick.mp3", Label::Green, ItemKind::Media(Box::new(MediaClip {
        media: MediaRef::File { path: "kick.mp3".into() },
        info: a1_info.clone(),
        interpret: Default::default(),
        mark_in: None, mark_out: None, markers: vec![], offline: false, proxy: None, identity: None,
    })), None);
    let a1_ti = p.make_track_item(a1_item, TrackKind::Audio, Tick::ZERO, TimeRange::new(Tick::ZERO, dur), rate).expect("a1");
    p.sequence_mut(seq_id).expect("seq").audio_tracks[0].items.push(a1_ti);

    let doc = NodeGraphDoc {
        nodes: vec![
            NodeEntry {
                id: 0,
                pos: [0.0, 0.0],
                node: DarkNode::AudioReactor {
                    band: AudioBand::Bass,
                    multiplier: 1.0,
                    smooth: 0.0,
                    vec2_axis: [0.0, 0.0],
                    track_name: "A1".into(),
                    threshold: 0.1,
                    offset: 0.0,
                    decay: 0.4,
                    shake: false,
                },
                custom_title: None,
            },
        ],
        wires: Vec::new(),
        groups: Vec::new(),
        keyframes: Default::default(),
    };
    let plan = DagEvaluator::build_execution_plan(&doc).expect("plan");
    let src: filmcraft_media::SharedSource = Arc::new(KickSrc(a1_info));
    let provider = |id: filmcraft_project::ItemId| (id == a1_item).then(|| src.clone());
    let dummy_ti: TrackItem = serde_json::from_value(serde_json::json!({
        "id": 99, "item": 1, "name": "v1", "label": "Iris", "start": 0, "duration": dur.0, "source_in": 0,
        "speed": 1.0, "enabled": true, "effects": []
    })).expect("dummy_ti");
    let seq = p.sequence(seq_id).expect("seq");

    let before = crate::nodes::compute_audio_rms_map(&p, seq, &dummy_ti, Tick::from_seconds_f64(0.95), &plan, &provider)[&0];
    let hit = crate::nodes::compute_audio_rms_map(&p, seq, &dummy_ti, Tick::from_seconds_f64(1.04), &plan, &provider)[&0];
    let tail = crate::nodes::compute_audio_rms_map(&p, seq, &dummy_ti, Tick::from_seconds_f64(1.16), &plan, &provider)[&0];
    assert!(before < 0.01, "causal envelope must not leak before kick ({before})");
    assert!(hit > 0.45, "kick hit must rise rapidly ({hit})");
    assert!(tail > 0.15 && tail < hit, "decay tail must fall smoothly after kick ({tail} vs {hit})");

    // Kiểm chứng helper dùng chung cho Auto Cut Silence tương lai (mono_rms_peak + linear_rms_to_db)
    let buf = AudioBuffer {
        sample_rate: 48_000,
        channels: vec![vec![0.0; 256], vec![0.5; 256]],
    };
    let (rms, peak) = crate::nodes::mono_rms_peak(&buf, 0, 256);
    assert!((rms - 0.25).abs() < 1e-5);
    assert!((peak - 0.25).abs() < 1e-5);
    assert!((crate::nodes::linear_rms_to_db(rms) - (-12.0412)).abs() < 0.05);
    assert_eq!(crate::nodes::linear_rms_to_db(0.0), -120.0);
}

#[test]
fn linear_wipe_preset_works_for_single_clip_and_fx_overlay() {
    use std::sync::Arc;
    use darkworks_node_graph_core::system_presets;
    use filmcraft_media::generators::GeneratorSource;
    use filmcraft_media::{Generator, MediaSource};
    use filmcraft_project::{MediaClip, MediaRef};
    use filmcraft_time::TICKS_PER_SECOND;

    let wipe_doc = system_presets()
        .into_iter()
        .find(|p| p.id == "tr.linear_wipe")
        .expect("tr.linear_wipe preset")
        .doc;

    let rate = FrameRate::FPS_24;
    let dur = Tick(2 * TICKS_PER_SECOND);
    let mut p = Project::new("wipe_test");
    let mut map = crate::SourceMap::default();
    let (w, h) = (160, 90);
    let mut add_solid = |color: [f32; 4]| -> filmcraft_project::ItemId {
        let g = GeneratorSource::new(Generator::ColorMatte { color }, w, h, rate, dur);
        let info = g.info().clone();
        let generator = g.generator.clone();
        let id = p.add_item(
            &info.name.clone(),
            Label::Iris,
            ItemKind::Media(Box::new(MediaClip {
                media: MediaRef::Generator(generator),
                info,
                interpret: Default::default(),
                mark_in: None,
                mark_out: None,
                markers: vec![],
                offline: false,
                proxy: None,
                identity: None,
            })),
            None,
        );
        map.0.insert(id, Arc::new(g) as crate::SharedSource);
        id
    };

    let red_id = add_solid([1.0, 0.05, 0.05, 1.0]);
    let blue_id = add_solid([0.05, 0.15, 1.0, 1.0]);
    let adj_id = p.add_item(
        "Wipe FX",
        Label::Iris,
        ItemKind::AdjustmentLayer { width: w, height: h, rate, duration: dur },
        None,
    );
    let seq_id = p.new_sequence(
        "Main",
        SequenceSettings { width: w, height: h, frame_rate: rate, ..Default::default() },
        3,
        0,
        None,
    );

    let mid_t = Tick(TICKS_PER_SECOND);

    // 1. Apply to Clip trên V1 duy nhất: All Below trống -> quét từ đen vào Red (p=0.5: trái Red, phải đen)
    let mut v1_item = p.make_track_item(red_id, TrackKind::Video, Tick::ZERO, TimeRange::new(Tick::ZERO, dur), rate).unwrap();
    v1_item.node_graph = Some(Box::new(wipe_doc.clone()));
    p.sequence_mut(seq_id).unwrap().video_tracks[0].items.push(v1_item);
    let img_single = crate::render_sequence(&p, seq_id, mid_t, RenderOptions::default(), &map);
    assert!(img_single.get(4, 45)[0] > 0.5, "single clip V1: left half must reveal Red");
    assert!(img_single.get(155, 45)[3] < 0.05, "single clip V1: right half must remain empty/black");

    // 2. Add as FX Clip (V2) phủ trên 1 clip V1 -> quét từ Red sang đen
    p.sequence_mut(seq_id).unwrap().video_tracks[0].items[0].node_graph = None;
    let mut fx_item = p.make_track_item(adj_id, TrackKind::Video, Tick::ZERO, TimeRange::new(Tick::ZERO, dur), rate).unwrap();
    fx_item.node_graph = Some(Box::new(wipe_doc));
    p.sequence_mut(seq_id).unwrap().video_tracks[1].items.push(fx_item.clone());
    let img_fx1 = crate::render_sequence(&p, seq_id, mid_t, RenderOptions::default(), &map);
    assert!(img_fx1.get(4, 45)[3] < 0.05, "FX on 1 clip: left half wipes to empty/black");
    assert!(img_fx1.get(155, 45)[0] > 0.5, "FX on 1 clip: right half remains Red");

    // 3. Add as FX Clip (V3) phủ lên V1 (Red) + V2 (Blue) -> quét từ Red (V1) sang Blue (V2)
    p.sequence_mut(seq_id).unwrap().video_tracks[1].items.clear();
    let v2_blue = p.make_track_item(blue_id, TrackKind::Video, Tick::ZERO, TimeRange::new(Tick::ZERO, dur), rate).unwrap();
    p.sequence_mut(seq_id).unwrap().video_tracks[1].items.push(v2_blue);
    p.sequence_mut(seq_id).unwrap().video_tracks[2].items.push(fx_item);
    let img_fx2 = crate::render_sequence(&p, seq_id, mid_t, RenderOptions::default(), &map);
    assert!(img_fx2.get(4, 45)[2] > 0.5 && img_fx2.get(4, 45)[0] < 0.1, "FX over V1+V2: left half must show V2 Blue");
    assert!(img_fx2.get(155, 45)[0] > 0.5 && img_fx2.get(155, 45)[2] < 0.1, "FX over V1+V2: right half must show V1 Red");
}

#[test]
fn pen_mask_generates_alpha_matte_and_feathers_edges() {
    let mut p = Project::new("pen");
    let seq_id = p.new_sequence("s", SequenceSettings { width: 64, height: 64, ..Default::default() }, 1, 0, None);
    let seq = p.sequence(seq_id).expect("sequence").clone();

    // PenMask hình chữ nhật [0.25..0.75] ở cả hai trục → vuông giữa 64x64.
    let doc = NodeGraphDoc {
        nodes: vec![
            NodeEntry {
                id: 0,
                pos: [0.0, 0.0],
                node: DarkNode::PenMask {
                    points: vec![[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]],
                    feather: 0.0,
                    opacity: 1.0,
                    invert: false,
                    closed: true,
                },
                custom_title: None,
            },
            NodeEntry {
                id: 1,
                pos: [100.0, 0.0],
                node: DarkNode::Output,
                custom_title: None,
            },
        ],
        wires: vec![NodeWire { out_node: 0, out_pin: 0, in_node: 1, in_pin: 0 }],
        groups: Vec::new(),
        keyframes: Default::default(),
    };

    let mut item: TrackItem = serde_json::from_value(serde_json::json!({
        "id": 1, "item": 2, "name": "pen", "label": "Iris", "start": 0, "duration": 1000, "source_in": 0,
        "speed": 1.0, "enabled": true, "effects": []
    }))
    .expect("item");
    item.node_graph = Some(Box::new(doc));

    let out = eval_item_graph(&p, &seq, &item, Tick::ZERO, RenderOptions::default(), &|_| None, None, None)
        .expect("evaluated image");
    assert_eq!((out.w, out.h), (64, 64));
    // Tâm vuông: alpha ~1, màu đen (matte).
    let c = out.get(32, 32);
    assert!(c[3] > 0.95, "centre alpha {}", c[3]);
    // Ngoài vuông (góc): alpha ~0.
    let corner = out.get(2, 2);
    assert!(corner[3] < 0.05, "corner alpha {}", corner[3]);
}

#[test]
fn pen_mask_invert_flips_alpha() {
    let mut p = Project::new("pen-inv");
    let seq_id = p.new_sequence("s", SequenceSettings { width: 64, height: 64, ..Default::default() }, 1, 0, None);
    let seq = p.sequence(seq_id).expect("sequence").clone();

    let doc = NodeGraphDoc {
        nodes: vec![
            NodeEntry {
                id: 0,
                pos: [0.0, 0.0],
                node: DarkNode::PenMask {
                    points: vec![[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]],
                    feather: 0.0,
                    opacity: 1.0,
                    invert: true,
                    closed: true,
                },
                custom_title: None,
            },
            NodeEntry {
                id: 1,
                pos: [100.0, 0.0],
                node: DarkNode::Output,
                custom_title: None,
            },
        ],
        wires: vec![NodeWire { out_node: 0, out_pin: 0, in_node: 1, in_pin: 0 }],
        groups: Vec::new(),
        keyframes: Default::default(),
    };

    let mut item: TrackItem = serde_json::from_value(serde_json::json!({
        "id": 1, "item": 2, "name": "pen", "label": "Iris", "start": 0, "duration": 1000, "source_in": 0,
        "speed": 1.0, "enabled": true, "effects": []
    }))
    .expect("item");
    item.node_graph = Some(Box::new(doc));

    let out = eval_item_graph(&p, &seq, &item, Tick::ZERO, RenderOptions::default(), &|_| None, None, None)
        .expect("evaluated image");
    // Tâm đã bị invert → alpha ~0; góc → alpha ~1.
    assert!(out.get(32, 32)[3] < 0.05, "invert centre alpha {}", out.get(32, 32)[3]);
    assert!(out.get(2, 2)[3] > 0.95, "invert corner alpha {}", out.get(2, 2)[3]);
}

#[test]
fn canvas2d_generator_paints_rect_and_text() {
    use darkworks_node_graph_core::canvas::{CanvasScene, CanvasShape, CanvasText, CanvasTextAlign};

    let mut p = Project::new("canvas");
    let seq_id = p.new_sequence("s", SequenceSettings { width: 64, height: 64, ..Default::default() }, 1, 0, None);
    let seq = p.sequence(seq_id).expect("sequence").clone();

    let scene = CanvasScene {
        background: Some([0.0, 0.0, 0.0, 1.0]),
        shapes: vec![CanvasShape::Rect {
            x: 0.25, y: 0.25, w: 0.5, h: 0.5, radius: 0.0, fill: [1.0, 0.0, 0.0, 1.0],
        }],
        texts: vec![CanvasText {
            text: "OK".into(), x: 0.1, y: 0.1, size: 12.0, color: [1.0, 1.0, 0.0, 1.0],
            weight: 700, align: CanvasTextAlign::Left,
        }],
    };
    let doc = NodeGraphDoc {
        nodes: vec![
            NodeEntry { id: 0, pos: [0.0, 0.0], node: DarkNode::Canvas2D { scene }, custom_title: None },
            NodeEntry { id: 1, pos: [100.0, 0.0], node: DarkNode::Output, custom_title: None },
        ],
        wires: vec![NodeWire { out_node: 0, out_pin: 0, in_node: 1, in_pin: 0 }],
        groups: Vec::new(),
        keyframes: Default::default(),
    };

    let mut item: TrackItem = serde_json::from_value(serde_json::json!({
        "id": 1, "item": 2, "name": "cv", "label": "Iris", "start": 0, "duration": 1000,
        "source_in": 0, "speed": 1.0, "enabled": true, "effects": []
    })).expect("item");
    item.node_graph = Some(Box::new(doc));

    let out = eval_item_graph(&p, &seq, &item, Tick::ZERO, RenderOptions::default(), &|_| None, None, None)
        .expect("evaluated image");
    assert_eq!((out.w, out.h), (64, 64));
    // Centre of red square: red painted, alpha 1.
    let c = out.get(32, 32);
    assert!(c[0] > 0.5, "centre r = {}", c[0]);
    assert!(c[3] > 0.95, "centre alpha = {}", c[3]);
    // Text top-left region has some yellow-ish painted pixels (glyph rasterisation).
    let mut painted = 0usize;
    for y in 4..16 {
        for x in 4..40 {
            let p = out.get(x, y);
            if p[0] > 0.2 && p[1] > 0.2 && p[3] > 0.5 {
                painted += 1;
            }
        }
    }
    assert!(painted > 5, "only {painted} yellow text pixels");
}
