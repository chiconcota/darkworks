//! Auto Cut Silence (Phase 5 - Task 5.1): tự động dò khoảng im lặng theo RMS/dB
//! (không dùng Silero VAD) rồi cắt & xóa dồn (ripple delete) sạch sẽ trong 1 bước Undo.
//!
//! Tái sử dụng `mono_rms_peak` / `linear_rms_to_db` từ `crates/render/src/nodes/audio_signals.rs`
//! theo Quyết định #45: phép đo RMS thuần túy, không phụ thuộc ONNX / model.
//! Khi `edit::extract` cắt clip tại biên khoảng lặng, mỗi mảnh còn lại giữ nguyên
//! `node_graph` (FX Node Graph) của clip gốc nhờ `split_track_at` clone toàn bộ `TrackItem`.

use serde_json::{json, Value};

use filmcraft_time::{Tick, TimeRange};

use crate::{EngineError, Session};

/// Ngưỡng dB mặc định: dưới mức này coi là im lặng (khoảng -40 dBFS là rất yên tĩnh).
const DEFAULT_THRESHOLD_DB: f64 = -40.0;
/// Khoảng im lặng tối thiểu (giây) để cắt.
const DEFAULT_MIN_SILENCE_SEC: f64 = 0.5;
/// Đệm giữ lại (giây) hai bên biên khoảng lặng để không cắt sát giọng nói.
const DEFAULT_PADDING_SEC: f64 = 0.1;
/// Cửa sổ phân tích RMS (miligiây). Cửa sổ nhỏ cho độ phân giải biên tốt hơn.
const WINDOW_MS: usize = 10;

/// Số mẫu trong một cửa sổ phân tích RMS (tối thiểu 32 mẫu để ổn định với sample rate thấp).
pub(crate) fn window_samples(sr: u32) -> usize {
    ((sr as usize * WINDOW_MS) / 1000).max(32)
}

/// Đọc tham số f64 với giá trị mặc định (giới hạn trong khoảng hợp lệ).
fn param_f64(p: &Value, key: &str, default: f64, lo: f64, hi: f64) -> f64 {
    p.get(key).and_then(Value::as_f64).unwrap_or(default).clamp(lo, hi)
}

/// Quét toàn bộ audio của sequence thành vector dB theo từng cửa sổ.
fn scan_loudness_db(
    s: &Session,
    seq_id: filmcraft_project::ItemId,
    total: Tick,
    sr: u32,
) -> Vec<f32> {
    let Some(seq) = s.project.sequence(seq_id) else {
        return Vec::new();
    };
    let provider = s.media.provider(s.project.clone(), s.services.clone());
    let total_samples = total.to_units_floor(i64::from(sr));
    let win = window_samples(sr);
    let mut db_per_win: Vec<f32> = Vec::new();
    let mut pos: i64 = 0;
    while pos < total_samples {
        let n = ((total_samples - pos) as usize).min(win);
        let buf = filmcraft_render::audio::mix_sequence(&s.project, seq, pos, n, &provider);
        let (rms, _) = filmcraft_render::nodes::mono_rms_peak(&buf, 0, n);
        db_per_win.push(filmcraft_render::nodes::linear_rms_to_db(rms));
        pos += i64::try_from(n).unwrap_or(0).max(1);
    }
    db_per_win
}

/// Gom các khoảng im lặng (sau khi thêm đệm) thành danh sách `TimeRange` không chồng lấn.
///
/// Dùng chung cho `timeline.autoCutSilence` và node `SilenceDetector` của Workflow Graph.
pub(crate) fn silence_cuts_from_db(
    db_per_win: &[f32],
    threshold_db: f32,
    min_silence: Tick,
    padding: Tick,
    sr: u32,
    win: usize,
) -> Vec<TimeRange> {
    let mut raw: Vec<TimeRange> = Vec::new();
    let mut run_start: Option<usize> = None;
    // Duyệt tới `len` (inclusive) để flush khoảng im lặng chạm cuối sequence.
    let mut i = 0;
    while i <= db_per_win.len() {
        let silent = i < db_per_win.len() && db_per_win[i] < threshold_db;
        if silent {
            run_start.get_or_insert(i);
        } else if let Some(st) = run_start.take() {
            let span_start = Tick::from_units((st * win) as i64, i64::from(sr));
            let span_end = Tick::from_units((i * win) as i64, i64::from(sr));
            if span_end - span_start >= min_silence {
                let cut_start = span_start + padding;
                let cut_end = span_end - padding;
                if cut_end > cut_start {
                    raw.push(TimeRange::new(cut_start, cut_end - cut_start));
                }
            }
        }
        i += 1;
    }
    // Gộp các khoảng chồng lấn / liền kề (sau đệm).
    raw.sort_by_key(|r| r.start);
    let mut merged: Vec<TimeRange> = Vec::new();
    for r in raw {
        if let Some(last) = merged.last_mut()
            && r.start <= last.end()
        {
            if r.end() > last.end() {
                last.duration = r.end() - last.start;
            }
            continue;
        }
        merged.push(r);
    }
    merged
}

/// Lệnh `timeline.autoCutSilence`: dò & cắt khoảng lặng của sequence đang mở.
pub fn auto_cut(s: &mut Session, p: &Value) -> Result<Value, EngineError> {
    let seq_id = s.state.active_sequence.ok_or(EngineError::NoSequence)?;
    let total = {
        let seq = s.project.sequence(seq_id).ok_or(EngineError::NoSequence)?;
        seq.duration()
    };
    if total <= Tick::ZERO {
        return Ok(json!({ "removed_seconds": 0.0, "cuts": 0 }));
    }
    let sr = s
        .project
        .sequence(seq_id)
        .map(|q| q.settings.sample_rate)
        .unwrap_or(48_000)
        .max(1);

    let threshold_db = param_f64(p, "thresholdDb", DEFAULT_THRESHOLD_DB, -90.0, 0.0) as f32;
    let min_silence = Tick::from_seconds_f64(param_f64(
        p,
        "minSilence",
        DEFAULT_MIN_SILENCE_SEC,
        0.05,
        30.0,
    ));
    let padding = Tick::from_seconds_f64(param_f64(p, "padding", DEFAULT_PADDING_SEC, 0.0, 2.0));

    // Quét read-only trước (không cần undo); sau đó áp edit trong 1 bước undo.
    let db_per_win = scan_loudness_db(s, seq_id, total, sr);
    let win = window_samples(sr);
    let cuts = silence_cuts_from_db(&db_per_win, threshold_db, min_silence, padding, sr, win);
    if cuts.is_empty() {
        return Ok(json!({ "removed_seconds": 0.0, "cuts": 0 }));
    }
    let cut_count = cuts.len();

    let removed = s.edit_sequence("Auto Cut Silence", |q, ctx, _st| {
        // Giữ nguyên FX Node Graph trên mảnh còn lại: `extract` split clip tại biên (clone TrackItem).
        Ok(filmcraft_edit::transcript::ripple_delete_ranges(q, cuts, ctx))
    })?;
    Ok(json!({
        "removed_seconds": removed.seconds(),
        "cuts": cut_count,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_cuts_finds_and_pads_gap() {
        // sr=3200, win=32 samples => mỗi cửa sổ = 10ms.
        let sr = 3200u32;
        let win = window_samples(sr);
        assert_eq!(win, 32);
        // 20 cửa sổ = 200ms; cửa sổ 5..12 im lặng (-60dB), còn lại ồn (0dB).
        let mut db = vec![0.0f32; 20];
        for d in &mut db[5..12] {
            *d = -60.0;
        }
        let min_silence = Tick::from_seconds_f64(0.05);
        let padding = Tick::from_seconds_f64(0.01);
        let cuts = silence_cuts_from_db(&db, -40.0, min_silence, padding, sr, win);
        assert_eq!(cuts.len(), 1);
        // span [50ms,120ms]; padding 10ms mỗi bên => [60ms,110ms].
        let c = &cuts[0];
        assert!((c.start.seconds() - 0.060).abs() < 1e-6);
        assert!((c.end().seconds() - 0.110).abs() < 1e-6);
    }

    #[test]
    fn silence_cuts_ignores_short_gaps() {
        let sr = 3200u32;
        let win = window_samples(sr);
        // Khoảng im lặng chỉ 3 cửa sổ = 30ms < min_silence 50ms => không cắt.
        let mut db = vec![0.0f32; 20];
        for d in &mut db[5..8] {
            *d = -60.0;
        }
        let cuts = silence_cuts_from_db(&db, -40.0, Tick::from_seconds_f64(0.05), Tick::ZERO, sr, win);
        assert!(cuts.is_empty());
    }

    #[test]
    fn silence_cuts_merges_adjacent_with_padding() {
        let sr = 3200u32;
        let win = window_samples(sr);
        // Hai khoảng im lặng cách nhau 1 cửa sổ (10ms); padding 10ms mỗi bên chạm nhau.
        let mut db = vec![0.0f32; 30];
        for d in &mut db[5..10] {
            *d = -60.0;
        }
        for d in &mut db[11..15] {
            *d = -60.0;
        }
        let padding = Tick::from_seconds_f64(0.010);
        let cuts = silence_cuts_from_db(&db, -40.0, Tick::from_seconds_f64(0.05), padding, sr, win);
        // Hai khoảng gộp thành một (chồng lấn sau đệm).
        assert_eq!(cuts.len(), 1);
    }
}
