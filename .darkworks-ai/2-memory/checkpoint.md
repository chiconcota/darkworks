# SỔ BÀN GIAO TIẾN ĐỘ CA KÍP: DARKWORKS (checkpoint.md)
@project: DARKWORKS | @phòng_ban: Node Graph & Preset Library Browser | @status: 🟢 Phase 4.5/4.6/4.7 + Phase 5.1/5.5 + Phase 6.1/6.2/6.3 đã nghiệm thu — **Release v0.2.0 đã publish** | 🟡 Còn Phase 4/5 tồn đọng
@session_end: 2026-12-31 | @next_session_focus: Phase 4 còn lại (Vello Canvas 2D `Task 4.1`–`4.4`, Transform Handles + Pen Mask `Task 4.7`, Multi-Branch GPU DAG `Task 4.8`) & Phase 5.6 Workflow Graph

> Sổ ghi chép bàn giao công việc giữa các phiên làm việc của AI.  
> Khi mở phiên mới (`/start_session`), nhân viên đọc file này để nắm tiến độ dở dang trong 3 giây.

---

## 0. TÓM TẮT PHIÊN 2026-12-31 (Phase 4.5/4.6/4.7 + Phase 5.1/5.5 + Phase 6.1/6.2/6.3)
- **Đã commit:** `9277faf` (Keyframe + `KeyframeCurve` Node), `bdb2bd9` (Ẩn `Effects`/`EffectControls`), `8e53431` (`timeline.autoCutSilence`), `93f992e` (Áp keyframe ở GPU path), `9284865` (Phase 6.1 software HEVC + AV1 encoders), `e16f807` (bump v0.2.0 + docs release).
- **Release v0.2.0:** Tag `v0.2.0` đã push, GitHub Release publish (What's New / Improvements / Fixes), binary `target/release/darkworks` 84 MB đính kèm. `cargo build --release --bin darkworks` PASS (5m40s).
- **Kiến trúc mới:** `KeyframeTrack`/`KeyframePoint`/`NodeKeyframeSet` (6 chế độ nội suy) + `apply_keyframe_overrides`; `DarkNode::KeyframeCurve`; `timeline.autoCutSilence` (RMS/dB, 1 bước Undo); `crates/export/src/hevc_av1.rs` (`HevcEncoder`/`Av1Encoder`, software baseline).
- **Phase 6.2 Memory Audit:** xác nhận LRU byte-budget caches (`FrameCache`, 1 GiB animated + GOP) đã khóa trần RAM từ Phase 1-3 — không cần code mới.
- **Test:** node-graph-core 18 pass; render 306 pass; export 162 pass (2 pre-existing H.264 fail không liên quan); ui-egui export 40 pass; clippy sạch; workspace check xanh.
- **Còn tồn đọng Phase 4/5 (chờ phiên sau):** Vello (chặn `crates.io` rate-limit), Transform Handles → `Transform2D`, Multi-Branch GPU DAG, Workflow Graph (5.6), AI Visual (5.3, chờ model ONNX), Phase 7 (post-milestone).

---

## 1. THÔNG TIN NHÁNH GIT & TRẠNG THÁI HIỆN TẠI
- **Nhánh Git:** Đang làm việc trên `feature/build-preset-library` (**working tree đang chứa trọn bộ nâng cấp Tầng B1/B2, cấu trúc `1 Main + 1 Folder`, `76` `.preset.json` mới và các bản sửa lỗi nghiệm thu GUI — chưa `git commit` / `git push`**).
- **Môi trường:** Linux x86_64, Pure Rust (`wgpu` + `egui` 0.37 + `egui_snarl`).
- **Kết quả kiểm toán cuối phiên (2026-12-04 — PASS):**
  - `cargo check --workspace --all-targets`: **PASS** (`0` errors).
  - `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`0` warnings, `0` errors).
  - `cargo xtask layers`: **PASS** (`layers: ok`).
  - `python3 .agents/harness/audit.py`: **PASS** (`Tổng số file kiểm toán: 950`, `Mã nguồn Darkworks đạt chuẩn: 36`, `Cảnh báo Darkworks (> 650 dòng): 0`, `Vi phạm Darkworks (>= 700 dòng): 0`, `Ngoại lệ Upstream / Vendor: 914`).
  - **Unit / Integration Tests đã chạy sau các đợt sửa mã nguồn tương ứng:**
    - `cargo test -p darkworks-node-graph-core`: **PASS** (`11 passed; 0 failed` — parse & DAG `149` preset nhúng, đủ `49/49` Transitions).
    - `cargo test -p darkworks-node-graph`: **PASS** (`15` `graph_tests` + `1` `history_tests`).
    - `cargo test -p filmcraft-gpu`: **PASS** (`58 passed; 0 failed; 4 ignored` + `1` `export_pipeline`).
    - `cargo test -p filmcraft-render --lib node_graph`: **PASS** (`12 passed; 0 failed` — gồm `tier_b1_and_b2_nodes_render_cleanly_without_nan`, `track_matte_feathered_circle_has_no_vertical_streaks`, `roughen_edges_tints_border_with_selected_color`, `volumetric_rays_center_matches_across_full_and_half_px_scale`).
    - `cargo test -p filmcraft-render --lib nodes::preview::tests`: **PASS** (`2 passed; 0 failed` — `18/18` Lumetri + toàn bộ `micro_fx_presets` thumbnails).
    - `cargo test -p filmcraft-ui-egui --test it node_graph`: **PASS** (`2 passed; 0 failed`).
    - *(Lưu ý ngoài phạm vi)* `cargo test -p filmcraft-engine`: `915 passed; 4 failed; 3 ignored` (4 test cũ về chuỗi tên `"Darkworks Default"` / `"Selection as Darkworks Project…"` vs `"FilmCraft"`).

---

## 2. DANH SÁCH FILE THAY ĐỔI TRONG CA 2026-12-04
- **Chuẩn hóa kiến trúc `1 File Main + 1 Folder Theo Nhóm` & Rules:**
  - [improve.md](file:///mnt/Data/darkworks/.agents/rules/improve.md) & [system_map.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/system_map.md) (bảng quy chuẩn 3.1).
  - [build.rs (gpu)](file:///mnt/Data/darkworks/crates/gpu/build.rs) + `crates/gpu/src/node_fx/{common,keyer,color,distort,stylize}.wgsl` + [node_fx.wgsl](file:///mnt/Data/darkworks/crates/gpu/src/node_fx.wgsl) + [node_fx.rs](file:///mnt/Data/darkworks/crates/gpu/src/node_fx.rs).
  - [node_controls.rs](file:///mnt/Data/darkworks/crates/node-graph/src/node_controls.rs) + `crates/node-graph/src/node_controls/{generators,color_keyer,blur_distort,transform_crop_blend,transition}.rs` (xóa `node_controls_fx.rs`).
  - [node.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/node.rs) + [node_methods.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/node_methods.rs) + [node_tests.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/node_tests.rs).
  - [signals.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/signals.rs) + [video_input.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/video_input.rs) + [audio_signals.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/audio_signals.rs).
- **L0 Schema & Tests (`darkworks-node-graph-core`):**
  - [color_grade_extra.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/color_grade_extra.rs), [transition_types.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/transition_types.rs) (`49` `TransitionType::ALL`), [node_fx_types.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/node_fx_types.rs), [lib.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/lib.rs), [preset_library.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset_library.rs).
- **L2–L3 Render & GPU (`filmcraft-render`, `filmcraft-gpu`):**
  - [color.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/color.rs), [color_extra.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/color_extra.rs), [blur_distort.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/blur_distort.rs), [stylize_fx.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/stylize_fx.rs), [node_fx_stylize_cpu.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/node_fx_stylize_cpu.rs), [node_fx_ops.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/node_fx_ops.rs), [shape.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/shape.rs), [transform_blend.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/transform_blend.rs), [gpu_plan.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/gpu_plan.rs), [node_graph.rs (render)](file:///mnt/Data/darkworks/crates/render/src/node_graph.rs), [nodes.rs](file:///mnt/Data/darkworks/crates/render/src/nodes.rs).
  - Tests: [fx_tests.rs](file:///mnt/Data/darkworks/crates/gpu/src/fx_tests.rs), [gpu_plan_tests.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/gpu_plan_tests.rs), [node_graph_tests.rs](file:///mnt/Data/darkworks/crates/render/src/node_graph_tests.rs), [node_graph_tier_b_tests.rs](file:///mnt/Data/darkworks/crates/render/src/node_graph_tier_b_tests.rs).
- **L5 UI (`darkworks-node-graph`, `filmcraft-ui-egui`) & Kho `149` Presets (`assets/presets/`):**
  - [viewer.rs](file:///mnt/Data/darkworks/crates/node-graph/src/viewer.rs), [graph_tests.rs](file:///mnt/Data/darkworks/crates/node-graph/tests/graph_tests.rs), [node_graph_bridge.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_bridge.rs), [node_graph_menus.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_menus.rs), [node_graph_quick_search.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_quick_search.rs).
  - Thêm **`76` `.preset.json` mới** (tổng **`149`** presets) + nâng cấp [rounded_crop_card.preset.json](file:///mnt/Data/darkworks/assets/presets/transform-motion/rounded_crop_card.preset.json) & [track_matte.preset.json](file:///mnt/Data/darkworks/assets/presets/keyer-matte/track_matte.preset.json).
- **Tài liệu 4 điểm chạm:**
  - [filmcraft-effect-migration.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/filmcraft-effect-migration.md), [node-graph/architecture.md](file:///mnt/Data/darkworks/.darkworks-ai/3-modules/node-graph/architecture.md), [decision-log.md](file:///mnt/Data/darkworks/.darkworks-ai/2-memory/decision-log.md) (**#51**), [system_map.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/system_map.md), [checkpoint.md](file:///mnt/Data/darkworks/.darkworks-ai/2-memory/checkpoint.md).

---

## 3. CÁC LỖI / BẪY ĐÃ GIẢI QUYẾT TRONG PHIÊN (RESOLVED ISSUES)
1. **`clippy::large_enum_variant` ở `DarkNode::ColorGrade` (`ColorGradeExtra`):**
   - **Fix:** Bọc `extra: Box<ColorGradeExtra>` trong `node.rs` (serde giữ JSON phẳng tương thích 100%, vừa nhỏ gọn vừa qua `-D warnings`).
2. **`Rounded Corner Crop` (`rounded_crop_card.preset.json`) không bo tròn góc trên ảnh dọc / FX Clip:**
   - **RCA:** Bản Đợt 1 ghép `ShapeGenerator(1680×920) + Blend`; với ảnh dọc hẹp hơn `1680px` trên nền 16:9, 4 góc bo rơi ra ngoài phần đen và cạnh ngang cắt vuông góc ảnh.
   - **Fix:** Chuyển `rounded_crop_card.preset.json` sang dùng **1 node `CropMask`** (`corner_radius: 96.0`, `feather: 1.5`, `NodeFxOp::RoundedCrop` GPU).
3. **`TrackMatte` xuất hiện 5 đường sọc trắng thẳng đứng phía dưới vòng tròn:**
   - **RCA:** `track_matte.preset.json` đặt `spill_suppress: 0.5` bật sẵn `Use Luma`, kết hợp `apply_track_matte` chia ngược `mp[0..2]/mp[3]` mà không nhân lại với `mp[3]`, khiến dư lượng sai số `f32` `~2e-6` từ `Gaussian` (`box_rows`) bị phóng đại thành `1.0`.
   - **Fix:** Nhân lại với `ma` và cắt ngưỡng `ma <= 1e-5` trong `color_extra.rs`; đặt `spill_suppress: 0.0` (Alpha Matte mặc định) trong `track_matte.preset.json`; khóa hồi quy bằng `track_matte_feathered_circle_has_no_vertical_streaks`.
4. **`RoughenEdges` đổi màu `Color:` không có tác dụng:**
   - **RCA:** `stylize_fx.rs` truyền `edge_color` nhưng thiếu `edge_type = 1` (`"Roughen Color"`), nên `stylize.rs` giữ mặc định `0` (`colored = false`).
   - **Fix:** Truyền `edge_type = 1` khi `!p.secondary && p.color[3] > 0.01`, thêm checkbox `Alpha Cut Only` (`blur_distort.rs`), khóa test `roughen_edges_tints_border_with_selected_color`.
5. **`VolumetricRays` nhân đôi `px_scale` ở preview `1/2` / `1/4`:**
   - **RCA:** `stylize_fx.rs` tính `cx_px` theo `img.w`, nhưng `volumetric_rays` gọi `effects::point` (`pv`) nhân thêm `cx.px_scale` lần nữa.
   - **Fix:** Chia cho `inv_scale = f64::from(p.px_scale.max(1e-4))` trong `stylize_fx.rs`, khóa test `volumetric_rays_center_matches_across_full_and_half_px_scale`.
6. **`PresetLibrary` (`"volumetric"` chứa chuỗi con `"lumetri"`):**
   - **Fix:** Test `search_aliases_and_categories_work` trong `preset_library.rs` kiểm `color_grade_presets()` đạt `18` kết quả `"lumetri"` và `system_presets()` `>= 18`.

---

## 4. KẾ HOẠCH BÀN GIAO CA KẾ TIẾP (NEXT ACTIONS CHECKLIST)
- [ ] **1. Commit nhánh `feature/build-preset-library` (sau khi Người Dùng xác nhận):** Rà `git status` và commit toàn bộ Tầng B1/B2 (`149` presets + các bản sửa GUI).
- [ ] **2. Khởi động Giai đoạn 4 ([master-plan-a-z.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/master-plan-a-z.md)):**
  - `Task 4.1`–`4.4`: Tích hợp **Vello + Cosmic-text GPU Canvas 2D Node** (`TextGenerator` / `ShapeGenerator` / Karaoke / SVG / Vello Mask Wipe).
  - `Task 4.5`–`4.6`: Hệ thống **Keyframe & `KeyframeCurve` Node** theo `Tick` (chuyển nhóm Motion Ease Presets).
  - `Task 4.7`: Nối **Transform Handles** trên Program Monitor với `Transform2D` + **Bezier/Pen Mask** trên `CropMask`, rồi ẩn `Effects` / `Effect Controls` cũ khỏi workspace mặc định.
  - `Task 4.8` *(cùng `Task 7.2` mục 3)*: **Multi-Branch GPU DAG Texture Pool** trên `gpu_plan.rs` + shader WGSL để các node 2+ đầu vào (`Blend` 2 dây, `Keyer` + `Matte`, `Transition` / `Whip`) chạy trực tiếp trên GPU VRAM không rớt CPU.
