//! H.265 / HEVC and AV1 encoders from craft-video's clean-room codecs, as
//! [`crate::registry::VideoEncoder`]s: sRGB/709 RGBA8 → limited-range BT.709 4:2:0 Main (8-bit),
//! length-prefixed (HEVC) / OBU (AV1) samples with the `hvcC` / `av1C` in the sample entry. Both
//! are I and P pictures only (no reordering), so a picture comes out in input order and `flush`
//! holds nothing. The 8-bit conversion is the shared [`super::h264_input`] helper; the codecs read
//! u16 sample planes, so it is widened with [`widen`].

use super::h264_input;
use super::{BitrateMode, ColorSignal, DEFAULT_CRF, EncodedPacket, EncoderFrame, ExportError, ExportSettings, Format, FrameRate, Result, SampleEntry, Stage, VideoEncoder, timed};
use filmcraft_isobmff::{Av1Config, HevcConfig, HevcNalArray};

/// The `hvcC` of a stream the clean-room encoder wrote: its own record, or (if it is ever
/// unreadable) one rebuilt from the VPS / SPS / PPS it wrote.
fn hevc_sample_config(enc: &craft_video::hevc::Encoder) -> HevcConfig {
    HevcConfig::parse(&enc.hvcc()).unwrap_or_else(|_| {
        let (vps, sps, pps) = { let p = enc.parameter_sets(); (p[0].clone(), p[1].clone(), p[2].clone()) };
        HevcConfig {
            general_profile_space: 0,
            general_tier_flag: false,
            general_profile_idc: if enc.config().profile == craft_video::hevc::Profile::Main10 { 2 } else { 1 },
            general_profile_compatibility_flags: 0,
            general_constraint_indicator_flags: 0x9000_0000_0000,
            general_level_idc: enc.level_idc(),
            min_spatial_segmentation_idc: 0,
            parallelism_type: 0,
            chroma_format_idc: 1,
            bit_depth_luma: enc.config().profile.bit_depth(),
            bit_depth_chroma: enc.config().profile.bit_depth(),
            avg_frame_rate: 0,
            constant_frame_rate: 0,
            num_temporal_layers: 1,
            temporal_id_nested: true,
            length_size: 4,
            arrays: vec![
                HevcNalArray { completeness: true, nal_type: 32, nalus: vec![vps] },
                HevcNalArray { completeness: true, nal_type: 33, nalus: vec![sps] },
                HevcNalArray { completeness: true, nal_type: 34, nalus: vec![pps] },
            ],
        }
    })
}

/// The `av1C` of a stream the clean-room encoder wrote: its own record, or (if it is ever
/// unreadable) one that keeps the sequence header OBU it wrote.
fn av1_sample_config(enc: &craft_video::av1::Encoder) -> Av1Config {
    Av1Config::parse(&enc.av1c()).unwrap_or_else(|_| Av1Config { config_obus: enc.sequence_header_obu(), ..Av1Config::default() })
}

/// H.265 / HEVC (clean-room encoder): 8-bit 4:2:0 Main, `hvcC` in the sample entry.
struct HevcEncoder {
    enc: craft_video::hevc::Encoder,
    w: u32,
    h: u32,
    rate: FrameRate,
    signal: ColorSignal,
    /// The stream's `hvcC`, read once (the parameter sets are fixed).
    cfg: HevcConfig,
    /// 8-bit conversion scratch.
    y8: Vec<u8>,
    u8: Vec<u8>,
    v8: Vec<u8>,
    /// The 4:2:0 planes the encoder reads (u16 slots holding 8-bit code values).
    y: Vec<u16>,
    u: Vec<u16>,
    v: Vec<u16>,
}

impl VideoEncoder for HevcEncoder {
    fn sample_entry(&self) -> SampleEntry {
        let mut e = SampleEntry::hevc(self.cfg.clone(), self.w as u16, self.h as u16);
        self.signal.apply_to(&mut e, false);
        e
    }
    fn timescale(&self) -> u32 {
        self.rate.num as u32
    }
    fn encode(&mut self, f: &EncoderFrame) -> Result<Vec<EncodedPacket>> {
        let w = f.width as usize;
        timed(Stage::Convert, || h264_input(f, self.signal, &mut self.y8, &mut self.u8, &mut self.v8));
        widen(&self.y8, &mut self.y);
        widen(&self.u8, &mut self.u);
        widen(&self.v8, &mut self.v);
        let frame = craft_video::hevc::Frame { y: &self.y, u: &self.u, v: &self.v, y_stride: w, uv_stride: w.div_ceil(2) };
        let p = self.enc.encode(&frame).map_err(|e| ExportError::Encode(e.to_string()))?;
        Ok(vec![EncodedPacket { data: p.data, key: p.keyframe, duration: self.rate.den as u32, composition_offset: 0 }])
    }
    fn flush(&mut self) -> Result<Vec<EncodedPacket>> {
        Ok(Vec::new())
    }
}

pub(crate) fn hevc_factory(format: Format, w: u32, h: u32, rate: FrameRate, s: &ExportSettings) -> Option<Result<Box<dyn VideoEncoder>>> {
    if format != Format::Hevc {
        return None;
    }
    let mut cfg = craft_video::hevc::EncoderConfig::new(w, h, rate.num as u32, rate.den as u32);
    cfg.keyint = s.keyframe_distance.filter(|k| *k > 0).unwrap_or_else(|| (rate.num as f64 / rate.den as f64 * 2.0).round().max(1.0) as u32);
    let kbps = s.bitrate_kbps.max(100);
    cfg.rate = match s.bitrate_mode {
        BitrateMode::Cbr => craft_video::hevc::RateControl::Bitrate { kbps },
        // CRF maps to constant QP, the only quality knob the encoder has
        BitrateMode::Crf => craft_video::hevc::RateControl::ConstantQp(if s.crf.is_finite() { s.crf.clamp(0.0, 51.0) as u8 } else { DEFAULT_CRF as u8 }),
        _ => craft_video::hevc::RateControl::Bitrate { kbps },
    };
    cfg.colour_primaries = s.signal.primaries;
    cfg.transfer_characteristics = s.signal.transfer;
    cfg.matrix_coeffs = s.signal.matrix;
    cfg.full_range = false;
    Some(
        craft_video::hevc::Encoder::new(cfg)
            .map(|enc| {
                let cfg = hevc_sample_config(&enc);
                let (y8, u8, v8, y, u, v) = Default::default();
                Box::new(HevcEncoder { enc, w, h, rate, signal: s.signal, cfg, y8, u8, v8, y, u, v }) as Box<dyn VideoEncoder>
            })
            .map_err(|e| ExportError::Encode(e.to_string())),
    )
}

/// AV1 (clean-room encoder): 8-bit 4:2:0 Main, `av1C` in the sample entry.
struct Av1Encoder {
    enc: craft_video::av1::Encoder,
    w: u32,
    h: u32,
    rate: FrameRate,
    signal: ColorSignal,
    /// The stream's `av1C`, read once (the sequence header is fixed).
    cfg: Av1Config,
    /// 8-bit conversion scratch.
    y8: Vec<u8>,
    u8: Vec<u8>,
    v8: Vec<u8>,
    /// The 4:2:0 planes the encoder reads (u16 slots holding 8-bit code values).
    y: Vec<u16>,
    u: Vec<u16>,
    v: Vec<u16>,
}

impl VideoEncoder for Av1Encoder {
    fn sample_entry(&self) -> SampleEntry {
        let mut e = SampleEntry::av1(self.cfg.clone(), self.w as u16, self.h as u16);
        self.signal.apply_to(&mut e, false);
        e
    }
    fn timescale(&self) -> u32 {
        self.rate.num as u32
    }
    fn encode(&mut self, f: &EncoderFrame) -> Result<Vec<EncodedPacket>> {
        let w = f.width as usize;
        timed(Stage::Convert, || h264_input(f, self.signal, &mut self.y8, &mut self.u8, &mut self.v8));
        widen(&self.y8, &mut self.y);
        widen(&self.u8, &mut self.u);
        widen(&self.v8, &mut self.v);
        let frame = craft_video::av1::Frame { y: &self.y, u: &self.u, v: &self.v, y_stride: w, uv_stride: w.div_ceil(2) };
        let p = self.enc.encode(&frame).map_err(|e| ExportError::Encode(e.to_string()))?;
        Ok(vec![EncodedPacket { data: p.data, key: p.keyframe, duration: self.rate.den as u32, composition_offset: 0 }])
    }
    fn flush(&mut self) -> Result<Vec<EncodedPacket>> {
        Ok(Vec::new())
    }
}

pub(crate) fn av1_factory(format: Format, w: u32, h: u32, rate: FrameRate, s: &ExportSettings) -> Option<Result<Box<dyn VideoEncoder>>> {
    if format != Format::Av1 {
        return None;
    }
    let mut cfg = craft_video::av1::EncoderConfig::new(w, h, rate.num as u32, rate.den as u32);
    cfg.keyint = s.keyframe_distance.filter(|k| *k > 0).unwrap_or_else(|| (rate.num as f64 / rate.den as f64 * 2.0).round().max(1.0) as u32);
    let kbps = s.bitrate_kbps.max(100);
    cfg.rate = match s.bitrate_mode {
        BitrateMode::Cbr => craft_video::av1::RateControl::Bitrate { kbps },
        // CRF maps to constant quantizer, the only quality knob the encoder has
        BitrateMode::Crf => craft_video::av1::RateControl::ConstantQ(if s.crf.is_finite() { s.crf.clamp(1.0, 255.0) as u8 } else { 100 }),
        _ => craft_video::av1::RateControl::Bitrate { kbps },
    };
    cfg.color_primaries = s.signal.primaries;
    cfg.transfer_characteristics = s.signal.transfer;
    cfg.matrix_coefficients = s.signal.matrix;
    cfg.full_range = false;
    Some(
        craft_video::av1::Encoder::new(cfg)
            .map(|enc| {
                let cfg = av1_sample_config(&enc);
                let (y8, u8, v8, y, u, v) = Default::default();
                Box::new(Av1Encoder { enc, w, h, rate, signal: s.signal, cfg, y8, u8, v8, y, u, v }) as Box<dyn VideoEncoder>
            })
            .map_err(|e| ExportError::Encode(e.to_string())),
    )
}

/// Widen an 8-bit plane into the u16 slots the clean-room HEVC / AV1 encoders read.
fn widen(plane8: &[u8], plane: &mut Vec<u16>) {
    plane.resize(plane8.len(), 0);
    for (d, &s) in plane.iter_mut().zip(plane8) {
        *d = u16::from(s);
    }
}

#[cfg(test)]
mod hevc_av1_tests {
    use super::*;
    use crate::registry::EncoderFactory;

    /// A picture of `w` x `h` with a smooth gradient, so both codecs have something to code.
    fn rgba_frame(w: u32, h: u32) -> Vec<u8> {
        (0..h)
            .flat_map(|y| (0..w).flat_map(move |x| [u8::try_from(x * 255 / w.max(1)).unwrap_or(0), u8::try_from(y * 255 / h.max(1)).unwrap_or(0), 128, 255]))
            .collect()
    }

    /// One picture through `factory`: the packet is non-empty, the sample entry is the codec's and
    /// carries its parameter sets, and `flush` is empty (no buffered pictures).
    fn one_picture(factory: EncoderFactory, format: Format, w: u32, h: u32, sample_ok: impl Fn(&SampleEntry) -> bool) {
        let settings = ExportSettings { format, bitrate_kbps: 1000, keyframe_distance: Some(1), ..Default::default() };
        let mut encoder = factory(format, w, h, FrameRate::FPS_24, &settings).unwrap().unwrap();
        assert_eq!(encoder.timescale(), 24);
        let rgba = rgba_frame(w, h);
        let packets = encoder.encode(&EncoderFrame { width: w, height: h, rgba: &rgba, hdr: None, index: 0 }).unwrap();
        assert_eq!(packets.len(), 1, "one access unit per picture");
        assert!(packets[0].key, "the first picture is a key picture");
        assert!(!packets[0].data.is_empty());
        assert_eq!(packets[0].duration, 1);
        assert_eq!(packets[0].composition_offset, 0);
        assert!(sample_ok(&encoder.sample_entry()), "the sample entry must carry the codec configuration");
        assert!(encoder.flush().unwrap().is_empty());
    }

    #[test]
    fn hevc_encodes_main_420_and_writes_hvcc() {
        use filmcraft_isobmff::CodecConfig;
        one_picture(hevc_factory, Format::Hevc, 64, 48, |e| {
            matches!(&e.codec, CodecConfig::Hevc(c) if !c.vps().is_empty() && !c.sps().is_empty() && !c.pps().is_empty())
        });
    }

    #[test]
    fn av1_encodes_main_420_and_writes_av1c() {
        use filmcraft_isobmff::CodecConfig;
        one_picture(av1_factory, Format::Av1, 64, 48, |e| {
            matches!(&e.codec, CodecConfig::Av1(c) if !c.config_obus.is_empty())
        });
    }
}
