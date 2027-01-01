//! Processor nodes of the Workflow Graph: silence detection over a mono audio buffer, reusing the
//! shared RMS/silence helper from `auto_cut`.

use filmcraft_time::Tick;

use crate::Result;

use super::super::value::{AudioBuffer, RuntimeValue};

/// `SilenceDetector` — RMS in dB per 10 ms window, runs below `threshold_db` lasting at least
/// `min_silence_sec` (plus `padding_sec` on both sides), merged into non-overlapping ranges.
pub(crate) fn silence_detector(
    audio: &AudioBuffer,
    threshold_db: f32,
    min_silence_sec: f32,
    padding_sec: f32,
) -> Result<RuntimeValue> {
    let sr = audio.sample_rate.max(1);
    let win = crate::auto_cut::window_samples(sr);
    let mut db_per_win: Vec<f32> = Vec::new();
    let mut pos = 0usize;
    while pos < audio.samples.len() {
        let n = (audio.samples.len() - pos).min(win);
        // One small window buffer per call keeps `mono_rms_peak` shared without cloning the mix.
        let window = filmcraft_frame::AudioBuffer {
            sample_rate: sr,
            channels: vec![audio.samples[pos..pos + n].to_vec()],
        };
        let (rms, _) = filmcraft_render::nodes::mono_rms_peak(&window, 0, n);
        db_per_win.push(filmcraft_render::nodes::linear_rms_to_db(rms));
        pos += n;
    }
    let threshold = if threshold_db.is_finite() {
        threshold_db.clamp(-120.0, 0.0)
    } else {
        -40.0
    };
    let min_silence = Tick::from_seconds_f64(f64::from(if min_silence_sec.is_finite() {
        min_silence_sec.max(0.0)
    } else {
        0.0
    }));
    let padding = Tick::from_seconds_f64(f64::from(if padding_sec.is_finite() {
        padding_sec.max(0.0)
    } else {
        0.0
    }));
    let ranges = crate::auto_cut::silence_cuts_from_db(&db_per_win, threshold, min_silence, padding, sr, win);
    Ok(RuntimeValue::Ranges(ranges))
}
