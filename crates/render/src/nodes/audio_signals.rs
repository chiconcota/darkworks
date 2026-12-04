//! Trích xuất tín hiệu Âm thanh nhân quả (`AudioReactor`) và helper RMS/dB dùng chung cho `Auto Cut Silence`.

use std::collections::HashMap;

use darkworks_node_graph_core::{AudioBand, DagDocPlan, DarkNode};
use filmcraft_frame::AudioBuffer;
use filmcraft_project::{Project, Sequence, Track, TrackItem};
use filmcraft_time::Tick;

use crate::SourceProvider;
use crate::nodes::signals::parse_track_index;

fn find_audio_track<'a>(seq: &'a Sequence, track_name: &str) -> Option<&'a Track> {
    if let Some(idx) = parse_track_index(track_name, 'A')
        && let Some(tr) = seq.audio_tracks.get(idx)
    {
        return Some(tr);
    }
    seq.audio_tracks
        .iter()
        .find(|tr| tr.name.eq_ignore_ascii_case(track_name.trim()))
}

#[derive(Clone, Copy)]
struct AudioWin {
    start: i64,
    frames: usize,
    sr: u32,
}

fn resolve_audio_buffer(
    track_name: &str,
    project: &Project,
    seq: &Sequence,
    current_item: &TrackItem,
    t: Tick,
    win: AudioWin,
    sources: &dyn SourceProvider,
) -> AudioBuffer {
    let key = track_name.trim();
    if key.is_empty() || key.eq_ignore_ascii_case("Master") || key.eq_ignore_ascii_case("Master Mix")
    {
        return crate::audio::mix_sequence(project, seq, win.start, win.frames, sources);
    }
    if key.eq_ignore_ascii_case("Linked") {
        if let Some(link_id) = current_item.link {
            let linked_track = seq
                .audio_tracks
                .iter()
                .find(|tr| tr.items.iter().any(|it| it.link == Some(link_id) && it.range().contains(t)))
                .or_else(|| {
                    seq.audio_tracks
                        .iter()
                        .find(|tr| tr.items.iter().any(|it| it.link == Some(link_id)))
                });
            if let Some(tr) = linked_track {
                return crate::audio::track_input(project, tr, win.start, win.frames, win.sr, sources);
            }
        }
        return crate::audio::mix_sequence(project, seq, win.start, win.frames, sources);
    }
    if let Some(tr) = find_audio_track(seq, key) {
        return crate::audio::track_input(project, tr, win.start, win.frames, win.sr, sources);
    }
    AudioBuffer {
        sample_rate: win.sr,
        channels: Vec::new(),
    }
}

/// Quy đổi biên độ RMS tuyến tính `[0.0..=1.0]` sang dBFS (`-120.0..=0.0`), dùng chung cho `AudioReactor` & Auto Cut Silence.
#[must_use]
pub fn linear_rms_to_db(rms: f32) -> f32 {
    if rms <= 1e-6 {
        -120.0
    } else {
        (20.0 * rms.log10()).clamp(-120.0, 0.0)
    }
}

/// Đo `(rms, peak)` gộp mono trên lát `[start..end]` của [`AudioBuffer`], dùng chung cho `AudioReactor` & Auto Cut Silence.
#[must_use]
pub fn mono_rms_peak(buf: &AudioBuffer, start: usize, end: usize) -> (f32, f32) {
    let Some(ch0) = buf.channels.first() else {
        return (0.0, 0.0);
    };
    let hi = end.min(ch0.len());
    let lo = start.min(hi);
    if lo >= hi {
        return (0.0, 0.0);
    }
    let ch1 = buf.channels.get(1);
    let mut sum_sq = 0.0f64;
    let mut peak = 0.0f32;
    for (i, &c0) in ch0.iter().enumerate().take(hi).skip(lo) {
        let s = ch1.map_or(c0, |c1| 0.5 * (c0 + c1[i]));
        let a = s.abs();
        if a > peak {
            peak = a;
        }
        sum_sq += (s as f64) * (s as f64);
    }
    let rms = (sum_sq / (hi - lo) as f64).sqrt() as f32;
    (rms, peak)
}

fn measure_band_envelope(
    buf: &AudioBuffer,
    band: AudioBand,
    smooth: f32,
    decay: f32,
    warmup: usize,
) -> f32 {
    let Some(ch0) = buf.channels.first() else {
        return 0.0;
    };
    let n = ch0.len();
    if n == 0 {
        return 0.0;
    }
    let sr = buf.sample_rate.max(8000) as f32;
    let dt = 1.0 / sr;
    let rc_alpha = |hz: f32| -> f32 {
        let rc = 1.0 / (std::f32::consts::TAU * hz.max(1.0));
        dt / (rc + dt)
    };
    let a_sub = rc_alpha(85.0);
    let a_bass = rc_alpha(160.0);
    let a_lmid = rc_alpha(450.0);
    let a_hmid = rc_alpha(2400.0);

    let ch1 = buf.channels.get(1);
    let measure_start = warmup.min(n.saturating_sub(1));
    let hop = 256usize;
    let tau_att = 0.002 + smooth.clamp(0.0, 1.0) * 0.120;
    let tau_dec = 0.015 + decay.clamp(0.0, 1.0).max(smooth.clamp(0.0, 1.0) * 0.4) * 0.450;

    let mut env = 0.0f32;
    let mut sum_sq = 0.0f64;
    let mut peak = 0.0f32;
    let mut count = 0usize;
    let mut lp1 = 0.0f32;
    let mut lp2 = 0.0f32;
    let mut lp_low = 0.0f32;

    for (i, &c0) in ch0.iter().enumerate() {
        let s = ch1.map_or(c0, |c1| 0.5 * (c0 + c1[i]));
        let val = match band {
            AudioBand::MasterPeak => s,
            AudioBand::SubBass => {
                lp1 += a_sub * (s - lp1);
                lp2 += a_sub * (lp1 - lp2);
                lp2
            }
            AudioBand::Bass => {
                lp1 += a_bass * (s - lp1);
                lp2 += a_bass * (lp1 - lp2);
                lp2
            }
            AudioBand::LowMid => {
                lp1 += a_lmid * (s - lp1);
                lp_low += a_bass * (s - lp_low);
                lp1 - lp_low
            }
            AudioBand::HighMid => {
                lp1 += a_hmid * (s - lp1);
                lp_low += a_lmid * (s - lp_low);
                lp1 - lp_low
            }
            AudioBand::Treble => {
                lp1 += a_hmid * (s - lp1);
                s - lp1
            }
        };
        if i >= measure_start {
            let abs_v = val.abs();
            if abs_v > peak {
                peak = abs_v;
            }
            sum_sq += (val as f64) * (val as f64);
            count += 1;
            if count >= hop || i + 1 == n {
                let rms = (sum_sq / count.max(1) as f64).sqrt() as f32;
                let energy = 0.55 * rms + 0.45 * peak;
                let level = (energy * 2.4).powf(0.85).clamp(0.0, 1.0);
                let dt_block = count as f32 / sr;
                let tau = if level > env { tau_att } else { tau_dec };
                let alpha = 1.0 - (-dt_block / tau).exp();
                env += alpha * (level - env);
                sum_sq = 0.0;
                peak = 0.0;
                count = 0;
            }
        }
    }
    env.clamp(0.0, 1.0)
}

/// Tính RMS/Envelope nhân quả riêng cho từng `AudioReactor` node theo nguồn track, `band`, `smooth` và `decay`.
pub(crate) fn compute_audio_rms_map(
    project: &Project,
    seq: &Sequence,
    current_item: &TrackItem,
    t: Tick,
    plan: &DagDocPlan,
    sources: &dyn SourceProvider,
) -> HashMap<usize, f32> {
    let mut reactors: Vec<(usize, AudioBand, f32, f32, String)> = Vec::new();
    let mut max_lookback_sec = 0.08f32;
    for s in &plan.steps {
        if let DarkNode::AudioReactor {
            band,
            smooth,
            decay,
            track_name,
            ..
        } = &s.node
        {
            let sm = smooth.clamp(0.0, 1.0);
            let dc = decay.clamp(0.0, 1.0);
            max_lookback_sec = max_lookback_sec.max(0.08 + dc.max(sm * 0.4) * 0.48);
            reactors.push((s.node_id, *band, sm, dc, track_name.clone()));
        }
    }
    let mut result = HashMap::new();
    if reactors.is_empty() {
        return result;
    }

    let sr = seq.settings.sample_rate.max(8000);
    let lookback_frames = (max_lookback_sec * sr as f32).round() as usize;
    let lookahead_frames = 256usize;
    let warmup = 2048usize;
    let total_frames = warmup + lookback_frames + lookahead_frames;
    let start = ((t.seconds() * sr as f64).round() as i64)
        .saturating_sub(lookback_frames as i64)
        .saturating_sub(warmup as i64);
    let win = AudioWin {
        start,
        frames: total_frames,
        sr,
    };

    let mut buffers: HashMap<String, AudioBuffer> = HashMap::new();
    for (id, band, smooth, decay, track_name) in reactors {
        let cache_key = track_name.trim().to_ascii_lowercase();
        let buf = buffers.entry(cache_key).or_insert_with(|| {
            resolve_audio_buffer(&track_name, project, seq, current_item, t, win, sources)
        });
        if buf.channels.is_empty() || buf.channels[0].is_empty() {
            result.insert(id, 0.0);
            continue;
        }
        let level = measure_band_envelope(buf, band, smooth, decay, warmup);
        result.insert(id, level);
    }
    result
}
