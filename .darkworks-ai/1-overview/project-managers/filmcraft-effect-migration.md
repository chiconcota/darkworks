# BẢNG QUẢN LÝ CHUYỂN GIAO EFFECT (FILMCRAFT) ➔ NODE PRESET (DARKWORKS)
@project: DARKWORKS | @module: Preset Library & Effect Migration | @status: 🟡 Đang triển khai cuốn chiếu (Phase 3 ➔ Phase 7)
@source_of_truth: [effect.rs](file:///mnt/Data/darkworks/crates/project/src/effect.rs), [vfx.rs](file:///mnt/Data/darkworks/crates/project/src/effect/vfx.rs), [audio.rs](file:///mnt/Data/darkworks/crates/project/src/effect/audio.rs), [vtransition.rs](file:///mnt/Data/darkworks/crates/project/src/vtransition.rs), [lumetri_presets.rs](file:///mnt/Data/darkworks/crates/render/src/lumetri_presets.rs)
@parent_plan: [preset-library-browser.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/preset-library-browser.md) | [master-plan-a-z.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/master-plan-a-z.md)

> **Nguyên tắc quản lý:** Không chuyển 1-đối-1 mù quáng toàn bộ `304` mục `effect_defs()` của FilmCraft sang Node rác. Chuyển giao cuốn chiếu theo từng **Phase** tương ứng với hạ tầng sẵn sàng, và loại bỏ có kiểm soát các mục `Legacy` / `Obsolete` / `VR 360°` / `Intrinsic` (chỉ giữ alias tìm kiếm khi cần).

---

## 1. TỔNG QUAN PHẠM VI KIỂM KÊ

| Nguồn FilmCraft (`crates/project` & `crates/render`) | Tổng số | Chuyển sang Node / Preset / Tool | Loại bỏ khỏi Preset UI (hoặc chỉ giữ Alias) | Tiến độ hiện tại |
| :--- | :---: | :---: | :---: | :--- |
| **Lumetri Color Presets** ([lumetri_presets.rs](file:///mnt/Data/darkworks/crates/render/src/lumetri_presets.rs)) | **18** | **18** | **0** | 🟢 **18/18** xong (`assets/presets/color-grade/`) |
| **Video Effects** (`52` Core + `74` Extended) | **126** | **~84** *(tính cả gộp vào Atomic Node)* | **~42** *(Legacy, Obsolete, VR 360°, Broadcast cũ)* | 🟢 **77** Micro-FX đã đóng gói (`assets/presets/*/` — xong Tầng A + B1) |
| **Video Transitions** (`84` Modern + `21` Legacy + `7` Obsolete) | **112** | **~76** *(2D ở Phase 3, Vello Phase 4, 3D/Flow Phase 7)* | **~36** *(21 Legacy + 7 Obsolete + 8 VR)* | 🟢 **49/49** `TransitionType` 2D đã có Preset (`assets/presets/transitions/` — xong Tầng A + B2) |
| **Audio Effects & Audio Transitions** (`55` + `3`) | **58** | **58** *(Phase 5 — Audio DSP & Edit-Point)* | **0** | ⚪ Chờ **Phase 5 (`Task 5.5`)** |
| **Intrinsic & Graphic Layers** (`6` Intrinsic + `2` Graphic) | **8** | **2** Graphic (`Task 4.1`–`4.4`) | **6** Intrinsic *(đã là `Transform2D`/Mixer/Timeline)* | ⚪ Chờ **Phase 4** |

---

## 2. BẢNG CHUYỂN GIAO EFFECT ➔ NODE PRESET THEO TỪNG PHASE

### A. GIAI ĐOẠN 3 (`Task 3.9` — Đang triển khai trên `feature/build-preset-library`)
*Phạm vi: Hiệu ứng màu, quang học, tách phông, biến dạng, chuyển cảnh 2D và chuyển động theo `TimeDriver` / `AudioReactor` không cần sửa kiến trúc lớn.*

| STT | Nhóm / Đợt | Effect FilmCraft (`id`) | Đích Darkworks (`DarkNode` / Preset) | Trạng thái | Lý do chuyển ngay ở Phase 3 |
| :---: | :--- | :--- | :--- | :---: | :--- |
| 1 | Đã xong | **18/18 `lumetri_presets`** | `ColorGrade` ➔ `color.*` (`18` Presets) | [x] | Đã nâng cấp `ColorGrade` + `ColorLookWheels` & `ColorCurve1D` CPU/GPU. |
| 2 | Đã xong | `gaussian_blur`, `directional_blur`, `radial_blur` *(blur)*, `unsharp_mask` | `BlurSharpen` ➔ `fx.gaussian_blur`, `fx.directional_blur`, `fx.radial_zoom_blur`, `fx.bokeh_glow`, `fx.unsharp_crisp` | [x] | `BlurSharpen` & `node_fx.wgsl` đã hỗ trợ đầy đủ GPU. |
| 3 | Đã xong | `vignette`, `mosaic`, `noise`, `wave_warp`, `turbulent_displace`, `find_edges`, `twirl`, `lens_distortion`, `mirror` | `DistortLens` ➔ `fx.soft_vignette`, `fx.chromatic_aberration`, `fx.retro_pixelate`, `fx.film_noise_grain`, `fx.liquid_ripple`, `fx.turbulent_heat`, `fx.edge_sketch`, `fx.twirl_vortex`, `fx.fisheye_wide`, `fx.mirror_split` | [x] | Đã có 13 `DistortType` chạy GPU trong `node_fx.wgsl`. |
| 4 | Đã xong | `ultra_key`, `invert`, `horizontal_flip`, `vertical_flip` | `Keyer` / `ColorGrade` / `Transform2D` ➔ `fx.chroma_key_green`, `fx.inverted_negative`, `fx.flip_horizontal`, `fx.flip_vertical` | [x] | Đã hoàn thiện `Ultra Keyer` Pro 3-pass GPU & `Transform2D`. |
| 5 | Đã xong | `cross_dissolve`/`film_dissolve`, `linear_wipe`, `motion_camera`, `blur_dissolve` | `Transition` + `TimeDriver(Clip01)` ➔ `tr.cross_dissolve`, `tr.linear_wipe`, `tr.zoom_push`, `tr.blur_dissolve` | [x] | Đã nối `DarkNode::Transition` dùng chung `transitions::apply_scaled`. |
| 6 | **Đợt 1 (Tầng A)** | `push` / `slide`, `iris_round`, `dip_to_black`, `dip_to_white` | `Transition` ➔ `tr.slide`, `tr.iris`, `tr.dip_black`, `tr.dip_white` | [x] | 4 `TransitionType` đã có sẵn trong code, đã đóng gói JSON vào `assets/presets/transitions/`. |
| 7 | **Đợt 1 (Tầng A)** | `brightness_contrast`, `tint`, `black_white`, `gamma_correction`, `posterize`, `offset`, `luma_key`, `crop`, `edge_feather`, `rounded_crop`, `box` blur, `focus_blur`, `shrink`, `spin` | Micro-Presets JSON trong `assets/presets/` (`fx.bw_high_contrast`, `fx.warm_tint`, `fx.gamma_lift`, `fx.posterize_pop`, `fx.offset_wrap`, `fx.luma_key_dark`, `fx.crop_cinema_239`, `fx.edge_feather_soft`, `fx.rounded_crop_card`, `fx.box_blur`, `fx.focus_spotlight_blur`, `fx.smooth_zoom_out`, `fx.spin_continuous`) | [x] | 100% dùng được ngay bằng 18 Atomic Nodes hiện có, không cần sửa shader/engine. |
| 8 | **Đợt 1 (Tầng A)** | `edge_glow`, `wonder_glow`, `echo_glow`, `rgb_split`, `light_leaks`, `camera_shake`, `wiggle`, `strobe` | Micro-Presets đa node (`fx.edge_glow`, `fx.wonder_glow`, `fx.rgb_split_glitch`, `fx.light_leak_warm`, `fx.camera_shake_handheld`, `fx.audio_strobe_flash`, `fx.audio_beat_shake`) | [x] | Ghép sẵn từ Atomic Nodes đang có (`FindEdges + Blur + Screen`, `TimeDriver SineLoop + Transform2D`, `AudioReactor`). |
| 9 | **Đợt 2 (Tầng B1)** | `levels`, `proc_amp`, `color_balance`, `three_way_color`, `leave_color`, `color_pass`, `change_to_color`, `color_replace`, `asc_cdl`, `channel_mix`, `video_limiter`, `extract` | Mở rộng `ColorGrade` / `Keyer` tái sử dụng `FxOp` đã có sẵn trong [gpufx.rs](file:///mnt/Data/darkworks/crates/render/src/gpufx.rs) (`GPU_EFFECTS`) + đóng gói 11 Presets (`assets/presets/color-fx/`, `assets/presets/keyer-matte/`) | [x] | Đã nâng cấp `ColorGradeExtra` & `KeyerMode` (CPU + GPU) và đóng gói đủ 11 `.preset.json`. |
| 10 | **Đợt 2 (Tầng B1)** | `drop_shadow`, `long_shadow`, `bevel_alpha`, `stroke`, `rounded_crop`, `alpha_adjust`, `track_matte`, `logo_cutout`, `spherize`, `magnify`, `emboss`, `color_emboss`, `channel_blur`, `gradient`, `four_color_gradient`, `glint`, `volumetric_rays`, `lens_flare`, `roughen_edges`, `brush_strokes`, `spacer`, `clone`, `auto_align`, `lighting_effects` | Bổ sung chế độ/pass cho `DistortLens`, `BlurSharpen`, `CropMask` (`RoundedCrop`), `ShapeGenerator` (`Linear`/`Radial`/`4-Color Gradient`) + đóng gói 24 Presets (`assets/presets/distort-stylize/`, `blur-glow/`, `keyer-matte/`, `transform-motion/`, `overlay-text/`) | [x] | Đã nâng cấp `stylize.wgsl` + CPU parity và đóng gói đầy đủ `.preset.json` (kể cả `grid_clone_tile`, `spacer_frame`, `lighting_spotlight`). |
| 11 | **Đợt 3 (Tầng B2)** | Transitions 2D phổ biến từ `vtransition.rs`: `additive_dissolve`, `dip_to_color`, `whip`, `split`, `cross_zoom`, `radial_wipe`, `clock_wipe`, `luma_fade`, `glitch`, `flash`, `glow`, `film_roll`, `roll`, `stretch`, `slice`, `wave`, `louver`, `frame`, `chaos`, `earthquake`, `flicker`, `glass`, `grunge`, `kaleidoscope`, `liquid_distortion`, `mosaic_transition`, `tv_power`, `vhs_damage`, `burn_chroma`, `chroma_leak`, `directional_blur_transition`, `flare`, `lens_blur`, `light_leak`, `light_sweep`, `phosphor`, `radial_blur`, `ray`, `solarize`, `stripe`, `zoom_blur` | Mở rộng 49 `TransitionType` trong `DarkNode::Transition` + đóng gói 41 Preset mới (tổng **49/49** `.preset.json` trong `assets/presets/transitions/`) | [x] | Đã nối `TransitionRenderParams` với `transitions::apply_scaled` và đóng gói đủ 49/49 preset 2D. |

---

### B. GIAI ĐOẠN 4 (`Task 4.1`–`4.8` — Vello 2D, Keyframe & Ẩn `Effects` / `Effect Controls` Cũ)

| STT | Effect FilmCraft (`id`) | Đích Darkworks (`DarkNode` / Preset) | Trạng thái | Lý do sang Phase 4 mới chuyển |
| :---: | :--- | :--- | :---: | :--- |
| 1 | `grow`, `shrink`, `move`, `spin` *(Animated Transform)*, `pop_motion`, `pull_motion`, `spring_motion`, `travel_motion`, `block_motion` | **Motion & Easing Presets** dùng `Transform2D` + `KeyframeCurve` Node / `NodeKeyframeTrack` (`EaseIn`/`EaseOut`/`CubicBezier`) | [ ] | Cần hệ thống **Keyframe & `KeyframeCurve` (`Task 4.5`–`4.6`)** theo `Tick` để có đường cong Ease-In/Out/Overshoot mượt thay cho `TimeDriver(Linear)`. |
| 2 | `graphic_text`, `graphic_shape`, `simple_text`, `metadata_burnin` | `TextGenerator` / `ShapeGenerator` (Vello + Cosmic-text GPU) + Presets Lower Third / Karaoke / Burn-in | [ ] | Cần **Vello Compute Pipeline (`Task 4.1`–`4.4`)** để hỗ trợ đa kiểu chữ, Karaoke, vector SVG sắc nét và gradient fill trên VRAM. |
| 3 | `shape_dissolve`, `shape_flow`, `star_wipe`, `neon_wipe`, `plateau_wipe`, `panel_wipe`, `soft_wipe`, `text_animator`, `typewriter` | **Vello Vector Mask Transitions** (`ShapeGenerator`/Vello Mask ➔ `Blend` / `BlurSharpen`) & Text Animator Presets | [ ] | Cần **Vello sinh Mask vector sắc nét (`Task 4.3`)** để tránh răng cưa khi phóng lớn và cho phép phát sáng viền Neon trên GPU. |
| 4 | `crop` (chế độ Mask tự do / đa giác) | `CropMask` Pro (`Edge Crop` + `Bezier / Pen Mask` nối `masks.rs` & `mask.wgsl` + chân `Matte Out`) | [ ] | Cần tích hợp **công cụ vẽ Pen/Ellipse trên Program Monitor (`Task 4.7`)** đồng bộ với Transform Handles. |
| 5 | **Cột mốc UI Phase 4** | **Ẩn `Video Effects` & `Effect Controls` cũ** khỏi workspace mặc định | [ ] | Chỉ ẩn sau khi đã có đủ Video Presets, Keyframes và Transform Handles trên Program Monitor (`Task 4.7`). |

---

### C. GIAI ĐOẠN 5 (`Task 5.1`–`5.6` — Audio DSP, Workflow Graph & Xóa Sạch `Effects` Cũ)

| STT | Effect FilmCraft (`id`) | Đích Darkworks (`Node` / `Workflow` / Tool) | Trạng thái | Lý do sang Phase 5 mới chuyển |
| :---: | :--- | :--- | :---: | :--- |
| 1 | **55 Audio Effects** trong [audio.rs](file:///mnt/Data/darkworks/crates/project/src/effect/audio.rs) *(Amplitude/Dynamics, Delay/Echo, Filter/EQ 10–30 band, Modulation, Noise/DeReverb/Speech Enhance, Reverb, Stereo, Pitch Shifter...)* | **Audio DSP Nodes / Audio Mixer Presets** (`Task 5.5`) | [ ] | Effect Node Graph hiện tại xử lý luồng ảnh (`Texture`); cần hạ tầng node/rack DSP âm thanh riêng (`Task 5.5`) để không trộn lẫn vào pipeline GPU 60 FPS. |
| 2 | **3 Audio Transitions:** `constant_power`, `constant_gain`, `exponential_fade` | Audio Crossfade Presets + **Edit-Point Transition Drag-Drop** trên Timeline (`Task 5.5`) | [ ] | Cần cơ chế kéo-thả Preset thẳng vào **điểm cắt (Edit Point)** giữa 2 clip Audio/Video trên Timeline. |
| 3 | `warp_stabilizer`, `auto_reframe`, `time_remap` *(batch speed)* | **`Workflow / Automation Graph`** (`Task 5.6`): Processor phân tích 1 lần ➔ bơm Keyframe `Transform2D` / `Speed` vào Clip qua `Session::execute` | [ ] | Không phải bộ lọc pixel 1-frame tại `t`; bắt buộc phân tích toàn bộ clip trước khi phát hoặc sửa thuộc tính Clip trên Timeline. |
| 4 | `echo`, `posterize_time` | Nâng cấp `VideoInput` nhận chân **`Time Offset / Frame Step`** (`t - Δt`) để nối `Blend` | [ ] | Cần đọc **nhiều khung hình ở các mốc thời gian khác nhau cùng lúc**, `VideoInput` 1-frame hiện tại chưa hỗ trợ. |
| 5 | **Cột mốc UI Phase 5** | **Xóa sạch `PanelKind::Effects` & `PanelKind::EffectControls` cũ** | [ ] | Chỉ xóa vĩnh viễn khi đã thay thế hoàn toàn cả Video, Audio lẫn Edit-Point Transitions (`Task 5.5`). |

---

### D. GIAI ĐOẠN 7 (`Task 7.1`–`7.3` — Sau Milestone Production: 3D, Optical Flow & Compound)

| STT | Effect FilmCraft (`id`) | Đích Darkworks (`DarkNode` / Preset) | Trạng thái | Lý do sang Phase 7 mới chuyển |
| :---: | :--- | :--- | :---: | :--- |
| 1 | `basic_3d`, `rotate_3d`, `corner_pin` | Atomic Node **`Transform 3D`** (Homography 3×3: `Pos X/Y/Z`, `Rot X/Y/Z`, `Perspective`, `Hide Backface`, 4-corner warp) trên `node_fx.wgsl` | [ ] | Cần toán học ma trận chiếu phối cảnh 3×3 riêng, tách bạch với Affine 2×3 của `Transform2D` (`Task 7.1`). |
| 2 | `page_peel`, `spin_3d`, `spinback_3d`, `roll_3d`, `flip_motion`, `fold_motion`, `morph_cut`, `motion_tween`, `burn_alpha` *(FBM)* | Mở rộng **`Transition 3D` & Optical Flow** (`flow::interpolate`, `cards.rs`, `burn_alpha`) | [ ] | Các phép biến dạng 3D thật (uốn trụ Page Peel, Cube/Spin 3D) và nội suy Optical Flow (`Morph Cut`) tốn tài nguyên, để sau khi hoàn tất bản Production 1–6 (`Task 7.2`). |

---

## 3. BẢNG CÁC EFFECT BỊ LOẠI BỎ KHỎI PRESET UI (KÈM LÝ DO)

> **Lưu ý tương thích:** Việc "loại bỏ" ở bảng dưới là **không tạo Node/Preset trùng lặp trên giao diện `Nodes & Presets`** để giữ kho Preset gọn sạch. Khi người dùng gõ tên cũ vào ô tìm kiếm, các hiệu ứng có bản thay thế sẽ được ánh xạ qua **Search Alias**; riêng backend `crates/render` vẫn được giữ nguyên trạng thái nền cho tới khi ngừng hỗ trợ project `.fcproj` cũ.

### 3.1. Nhóm `Legacy` Video Effects (`11` IDs trùng lặp / đời cũ)
*Nhận xét: `crop` và `edge_feather` tuy gắn tag `vfx::LEGACY` trong `effect.rs` nhưng được **giữ lại** (chuyển sang `CropMask` ở Phase 3 Đợt 1); các ID còn lại dưới đây bị loại bỏ:*

| ID FilmCraft | Tên hiển thị | Lý do loại bỏ | Ánh xạ Search Alias sang Darkworks |
| :--- | :--- | :--- | :--- |
| `gaussian_blur_legacy` | Gaussian Blur (Legacy) | Trùng hoàn toàn với `gaussian_blur` bản mới GPU. | ➔ `fx.gaussian_blur` |
| `directional_blur_legacy` | Directional Blur (Legacy) | Trùng hoàn toàn với `directional_blur` bản mới GPU. | ➔ `fx.directional_blur` |
| `mosaic_legacy` | Mosaic (Legacy) | Trùng hoàn toàn với `mosaic` (`Pixelate` GPU). | ➔ `fx.retro_pixelate` |
| `noise_legacy` | Noise (Legacy) | Trùng hoàn toàn với `noise` (`NoiseGrain` GPU). | ➔ `fx.film_noise_grain` |
| `twirl_legacy` | Twirl (Legacy) | Trùng hoàn toàn với `twirl` (`Twirl` GPU). | ➔ `fx.twirl_vortex` |
| `magnify_legacy` | Magnify (Legacy) | Trùng với `magnify` bản mới. | ➔ Preset `Magnify` (Đợt 2) |
| `linear_wipe_legacy` | Linear Wipe (Legacy) | Trùng với Transition `linear_wipe` hiện đại. | ➔ `tr.linear_wipe` |
| `gradient_wipe_legacy` | Gradient Wipe (Legacy) | Đã bị thay thế bởi `vr_gradient_wipe` / Vello Mask Wipe. | ➔ `Transition` / Vello Wipe |
| `camera_blur` | Camera Blur | Bản cũ của `bokeh_blur` / `gaussian_blur`. | ➔ `fx.bokeh_glow` / `fx.gaussian_blur` |
| `replicate` | Replicate | Hiệu ứng chia ô lặp lưới lỗi thời ít dùng thực tế; dễ tự làm bằng `Offset` / `CustomWgsl`. | *(Bỏ hẳn)* |
| `ramp` | Ramp | Trùng với `gradient` (2-Color Gradient) bản mới. | ➔ Preset `Gradient` (Đợt 2) |

### 3.2. Nhóm `Obsolete` Video Effects (`10` IDs đã ngừng phát triển từ Premiere)
*Nhận xét: Các mục gắn `vfx::OBSOLETE` nhưng vẫn hữu ích thực tế (`color_balance`, `three_way_color`, `leave_color`, `change_to_color`, `emboss`, `bevel_alpha`) được **giữ lại** ở Phase 3 Đợt 2; các ID lỗi thời thực sự bị loại bỏ:*

| ID FilmCraft | Tên hiển thị | Lý do loại bỏ | Ghi chú / Thay thế |
| :--- | :--- | :--- | :--- |
| `cell_pattern` | Cell Pattern | Bộ sinh nhiễu cellular 2D cổ điển, ít dùng trong dựng video hiện đại. | Có thể viết bằng `CustomWgsl` nếu cần. |
| `checkerboard` | Checkerboard | Bàn cờ 2D cũ, không cần chiếm 1 node/preset riêng. | Có thể viết bằng `CustomWgsl` nếu cần. |
| `ellipse` | Ellipse | Trùng chức năng với `ShapeGenerator` (`Circle` / `RoundedRectangle`). | Dùng `ShapeGenerator`. |
| `circle` | Circle | Trùng hoàn toàn với `ShapeGenerator` (`Circle`). | Dùng `ShapeGenerator`. |
| `grid` | Grid | Bộ sinh lưới đường thẳng cũ, dễ gây rác thư viện. | Dùng `CustomWgsl` hoặc SVG (Phase 4). |
| `paint_bucket` | Paint Bucket | Tô màu flood-fill kiểu bitmap cũ, không phù hợp pipeline shader 60 FPS. | Bỏ hẳn; dùng `Keyer` + `ShapeGenerator`. |
| `write_on` | Write-on | Vẽ nét chấm cọ thô bằng tọa độ điểm kiểu cũ. | Thay bằng Vello Path Reveal (Phase 4). |
| `lightning` | Lightning | Hiệu ứng tia sét giả 2D cổ điển trông rất giả, không phù hợp NLE hiện đại. | Bỏ hẳn (dùng overlay asset thực tế). |
| `timecode`, `clip_name` | Timecode / Clip Name | Bản sơ khai của `metadata_burnin`. | Gộp vào `metadata_burnin` / `TextGenerator` (Phase 4). |
| `median` | Median | Khử nhiễu theo trung vị bán kính nhỏ chạy CPU chậm, ít dùng thay vì `BlurSharpen`. | Bỏ khỏi UI Preset. |

### 3.3. Nhóm `Legacy` Video Transitions (`21` IDs) & `Obsolete` Video Transitions (`7` IDs)
*Lý do chung: Premiere 26 chuyển sang bộ chuyển cảnh hiện đại (`film_dissolve`, `push`, `linear_wipe`, `cross_zoom`, `dip_to_black`...); giữ 28 ID cũ trong bảng Preset sẽ làm nhân đôi trùng lặp.*

| Nhóm | Danh sách đầy đủ ID FilmCraft | Lý do & Cách xử lý |
| :--- | :--- | :--- |
| **Legacy Video Transitions (`21` IDs)** | `additive_dissolve_legacy`, `barn_doors`, `center_split`, `clock_wipe_legacy`, `cross_dissolve_legacy`, `cross_zoom_legacy`, `dip_to_black_legacy`, `dip_to_white_legacy`, `film_dissolve_legacy`, `inset`, `iris_box`, `iris_cross`, `iris_diamond`, `iris_round`, `non_additive_dissolve`, `push_legacy`, `radial_wipe_legacy`, `slide_legacy`, `split_legacy`, `whip_legacy`, `wipe` | **Loại khỏi Preset UI** vì trùng trực tiếp với bản hiện đại (`additive_dissolve`, `cross_dissolve`, `push`, `slide`, `split`, `whip`, `clock_wipe`, `radial_wipe`, `linear_wipe`). Riêng `iris_round` đã map làm alias cho `tr.iris`. |
| **Obsolete Video Transitions (`7` IDs)** | `band_slide`, `checker_wipe`, `cube_spin`, `flip_over`, `gradient_wipe`, `page_turn`, `venetian_blinds` | **Loại bỏ hẳn khỏi Preset UI** vì quá lỗi thời (kiểu PowerPoint/Premiere đời cổ); `cube_spin` / `page_turn` nếu cần 3D đã có `spin_3d` / `page_peel` ở Phase 7. |

### 3.4. Nhóm `Immersive Video (VR 360°)` (`19` IDs = `11` Video Effects + `8` Transitions)

| Nhóm | Danh sách đầy đủ ID FilmCraft | Lý do loại bỏ | Ánh xạ Alias cho phần dùng được ở Video 2D |
| :--- | :--- | :--- | :--- |
| **VR Video Effects (`11` IDs)** | `vr_blur`, `vr_chromatic_aberrations`, `vr_color_gradients`, `vr_denoise`, `vr_digital_glitch`, `vr_fractal_noise`, `vr_glow`, `vr_plane_to_sphere`, `vr_projection`, `vr_rotate_sphere`, `vr_sharpen` | Darkworks tập trung dựng video 2D phẳng, không làm trình dựng VR 360° equirectangular. | `vr_glow` ➔ `fx.bokeh_glow`<br>`vr_blur` ➔ `fx.gaussian_blur`<br>`vr_chromatic_aberrations` ➔ `fx.chromatic_aberration`<br>`vr_sharpen` ➔ `fx.unsharp_crisp` |
| **VR Transitions (`8` IDs)** | `vr_chroma_leaks`, `vr_gradient_wipe`, `vr_iris_wipe`, `vr_light_leaks`, `vr_light_rays`, `vr_mobius_zoom`, `vr_random_blocks`, `vr_spherical_blur` | Tương tự trên (chỉ phục vụ không gian cầu 360°). | `vr_iris_wipe` ➔ `tr.iris`<br>`vr_light_leaks` / `vr_chroma_leaks` ➔ `light_leak` / `chroma_leak` |

### 3.5. Nhóm `Intrinsic` (`6` IDs) & Đồ cũ Broadcast (`2` IDs)

| ID FilmCraft | Tên hiển thị | Lý do loại bỏ khỏi Preset Library |
| :--- | :--- | :--- |
| `motion`, `opacity`, `time_remap` | Motion, Opacity, Time Remapping | Là thuộc tính cố hữu của mọi Clip (đã tương ứng với `Transform2D`, `Blend`, và Clip Speed trên Timeline), không phải Preset gắn thêm. |
| `volume`, `channel_volume`, `panner` | Volume, Channel Volume, Panner | Là thuộc tính cố hữu của Audio Track / Audio Mixer, không phải Preset hình ảnh. |
| `reduce_interlace_flicker` | Reduce Interlace Flicker | Chỉ xử lý tín hiệu truyền hình xen kẽ (interlaced CRT 480i/1080i) lỗi thời, video hiện đại toàn bộ là progressive. |
| `cineon_converter` | Cineon Converter | Chuyển đổi dải màu log phim nhựa DPX Cineon 10-bit cổ điển, không cần thiết khi đã có `ColorGrade` + LUTs. |
