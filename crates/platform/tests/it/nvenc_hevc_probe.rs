//! The HEVC availability probe of the NVENC backend: it opens one small encoder session, once. Its own
//! test binary so that "first call" means a fresh process (driver load, Direct3D 11 device, NVENC
//! session and encoder initialisation all included).
#![cfg(target_os = "windows")]

use std::time::{Duration, Instant};

use filmcraft_export::Format;
use filmcraft_platform::nvenc::hevc_available;

#[test]
fn the_probe_runs_once_and_registers_the_format() {
    let _one = crate::common::NVENC_SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let t0 = Instant::now();
    let first = hevc_available();
    let cold = t0.elapsed();
    let t1 = Instant::now();
    let again = hevc_available();
    let warm = t1.elapsed();
    eprintln!("first HEVC probe in a fresh process: {cold:?} (available: {first}); the cached answer: {warm:?}");
    assert_eq!(first, again);
    assert!(warm < Duration::from_millis(50), "the answer is cached: {warm:?}");

    // `register` makes the probe answer cached; `available(Hevc)` is always true because the
    // built-in software H.265 encoder is the baseline (NVENC only adds a faster path)
    assert!(filmcraft_export::available(Format::Hevc), "the built-in software H.265 encoder is always available");
    filmcraft_platform::register();
    filmcraft_platform::register();
    assert!(filmcraft_export::available(Format::Hevc));
    assert!(filmcraft_export::available(Format::H264));
}
