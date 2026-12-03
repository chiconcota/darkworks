# SỔ BÀN GIAO TIẾN ĐỘ CA KÍP: DARKWORKS (checkpoint.md)
@project: DARKWORKS | @phòng_ban: Node Graph & Preset Library Browser | @status: 🟢 Đã Test Thực Tế & Commit Tầng A (73 Presets + Preset Packs + Auto-Fit Group + Transition Fix)
@session_end: 2026-12-03 | @next_session_focus: Triển khai Phase 3 — Đợt 2 (Tầng B1): Nâng cấp gọn Atomic Nodes tái sử dụng các `FxOp` GPU sẵn có của FilmCraft & đóng gói `.preset.json`

> Sổ ghi chép bàn giao công việc giữa các phiên làm việc của AI.  
> Khi mở phiên mới (`/start_session`), nhân viên đọc file này để nắm tiến độ dở dang trong 3 giây.

---

## 1. THÔNG TIN NHÁNH GIT & TRẠNG THÁI HIỆN TẠI
- **Nhánh Git:** Đang làm việc trên `feature/build-preset-library` (đã commit trọn bộ Tầng A + bản sửa nghiệm thu GUI ngày 2026-12-03; chưa push lên remote).
- **Môi trường:** Linux x86_64, Pure Rust (`wgpu` + `egui` 0.37 + `egui_snarl`).
- **Kết quả kiểm toán cuối phiên (2026-12-03 — PASS 100%):**
  - `cargo check --workspace --all-targets`: **PASS** (`0` errors).
  - `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`0` warnings, `0` errors).
  - `cargo test -p darkworks-node-graph-core -p darkworks-node-graph`: **PASS** (`10` core unit tests + `15` graph tests + `1` history test).
  - `cargo test -p filmcraft-render --lib node_graph::tests`: **PASS** (`8/8` — gồm test hồi quy `linear_wipe_preset_works_for_single_clip_and_fx_overlay`).
  - `cargo test -p filmcraft-render --lib nodes::`: **PASS** (`13/13` — gồm 18/18 ColorGrade + toàn bộ Micro-FX thumbnails).
  - `cargo test -p filmcraft-engine --lib node_graph_presets`: **PASS** (`1/1`).
  - `cargo test -p filmcraft-ui-egui --test it node_graph_browser_ui`: **PASS** (`2/2`, gồm test `user_preset_packs_scan_recursively_and_delete_safely`).
  - `cargo xtask layers`: **PASS** (`layers: ok`).
  - `python3 .agents/harness/audit.py`: **PASS** (`Tổng số file kiểm toán: 935`, `Mã nguồn Darkworks đạt chuẩn: 28`, `Cảnh báo Darkworks (> 650 dòng): 0`, `Vi phạm Darkworks (>= 700 dòng): 0`, `Ngoại lệ Upstream / Vendor: 907`).

---

## 2. DANH SÁCH FILE THAY ĐỔI TRONG CA 2026-12-03 (VÀ TOÀN BỘ ĐỢT TẦNG A)
- **`assets/presets/` (`73` file `.preset.json`):** `builtin/` (`5`), `color-grade/` (`18`), `color-fx/` (`3`), `blur-glow/` (`10`), `distort-stylize/` (`14`), `keyer-matte/` (`2`), `transform-motion/` (`9`), `overlay-text/` (`1`), `transitions/` (`8`), `audio-fx/` (`3`). Ca 2026-12-03 đã dọn `TimeDriver` thừa ở [audio_waveform.preset.json](file:///mnt/Data/darkworks/assets/presets/builtin/audio_waveform.preset.json), nối `TimeDriver -> TextGenerator (Pos Mod)` ở [news_ticker.preset.json](file:///mnt/Data/darkworks/assets/presets/builtin/news_ticker.preset.json), và nới khoảng cách cột ngang `>= 390px` + khoảng cách dọc trên toàn bộ `73` files.
- [build.rs (node-graph-core)](file:///mnt/Data/darkworks/crates/node-graph-core/build.rs) (`59` dòng) & [preset_library.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset_library.rs) (`270` dòng): Quét đệ quy `assets/presets/` lúc compile qua `OnceLock`, tách [preset_catalog_color.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset_catalog_color.rs) (`9` dòng) & [preset_catalog_fx.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset_catalog_fx.rs) (`9` dòng).
- [preset.rs (node-graph-core)](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset.rs) (`540` dòng) & [preset_tests.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset_tests.rs) (`194` dòng): Thêm `id`, `pack`, `aliases`, `ensure_preset_visual_group`, `chain_node_graphs_with_label` (tự bọc Visual Group theo tên Preset và nới `dx >= 360px` khi Chain).
- [viewer.rs (node-graph)](file:///mnt/Data/darkworks/crates/node-graph/src/viewer.rs) (`618` dòng), [group.rs](file:///mnt/Data/darkworks/crates/node-graph/src/group.rs) (`210` dòng), [lib.rs (node-graph)](file:///mnt/Data/darkworks/crates/node-graph/src/lib.rs), [preset.rs (node-graph)](file:///mnt/Data/darkworks/crates/node-graph/src/preset.rs) (`109` dòng): Đo `node_rects` thực tế trong `final_node_rect`, bổ sung `fit_exact_rects`.
- [node_graph.rs (ui-egui)](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph.rs) (`635` dòng), [node_graph_groups.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_groups.rs) (`495` dòng), [node_graph_presets.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_presets.rs) (`518` dòng), [node_graph_thumb_cache.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_thumb_cache.rs) (`210` dòng), [node_graph_browser_ui.rs](file:///mnt/Data/darkworks/crates/ui-egui/tests/it/node_graph_browser_ui.rs): Auto-fit Visual Group bằng `node_rects` thật, `Preset Packs` đệ quy & xóa an toàn `user:<rel_path>`.
- [signals.rs (render)](file:///mnt/Data/darkworks/crates/render/src/nodes/signals.rs) (`678` dòng), [node_graph.rs (render)](file:///mnt/Data/darkworks/crates/render/src/node_graph.rs) (`530` dòng), [gpu_plan.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/gpu_plan.rs) (`392` dòng), [node_graph_tests.rs](file:///mnt/Data/darkworks/crates/render/src/node_graph_tests.rs) (`569` dòng), [node_graph_presets.rs (engine)](file:///mnt/Data/darkworks/crates/engine/src/node_graph_presets.rs): Fix `All Below`/`Auto` cho `Transition` (`V1` & `FX Clip`), cập nhật `graph_replaces_below`, bổ sung test hồi quy.
- Tài liệu cập nhật: [architecture.md](file:///mnt/Data/darkworks/.darkworks-ai/3-modules/node-graph/architecture.md), [decision-log.md](file:///mnt/Data/darkworks/.darkworks-ai/2-memory/decision-log.md) (**#50**), [system_map.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/system_map.md), [checkpoint.md](file:///mnt/Data/darkworks/.darkworks-ai/2-memory/checkpoint.md).

---

## 3. CÁC LỖI / BẪY ĐÃ GIẢI QUYẾT TRONG PHIÊN (RESOLVED ISSUES)
1. **`Audio Waveform` thừa `TimeDriver` & `News Ticker` chưa nối `TimeDriver`:**
   - **RCA:** Di sản `let _ = time_id;` từ code Rust cũ khi chuyển sang JSON.
   - **Fix:** Xóa `TimeDriver` khỏi `audio_waveform.preset.json` (`RippleWave` tự chạy theo `time_sec`); nối `TimeDriver (Vec2 Out)` ➔ `TextGenerator (Pos Mod)` với `vec2_axis: [-60.0, 0.0]` trong `news_ticker.preset.json`.
2. **Visual Group thiếu cho 67 Presets & khung Group bị tràn node hoặc phình to khi zoom:**
   - **RCA:** (a) 67 preset JSON chưa có `"groups"` và `Ctrl+G`/`Auto-Fit` đoán cứng kích thước `220×160`; (b) `egui_snarl::SnarlViewer::final_node_rect` truyền `rect` đã nằm sẵn trong **Graph Space** (`snarl_layer_id` đã áp `to_global`), việc nhân thêm `to_global.inverse()` làm khung Group phóng đại/lệch khi zoom out.
   - **Fix:** Lưu trực tiếp `rect` trong `final_node_rect`, dùng `apply_pending_group_fits` + `request_repaint()`, thêm `ensure_preset_visual_group` / `chain_node_graphs_with_label`, và nới khoảng cách node trên `73` JSON.
3. **`Linear Wipe (2s)` (và 8 Transition Presets) không thấy chuyển cảnh:**
   - **RCA:** `resolve_video_input` dùng `.or(clip_image)` cho `All Below` và `.or(below_image)` cho `Auto`, nên cả khi `Apply to Clip` trên `V1` lẫn `Add as FX Clip` đều khiến `Clip A == Clip B`.
   - **Fix:** Bỏ `.or(clip_image)` ở `All Below`; khi `FX Clip` chạy đồ thị có cả `All Below` và `Auto`, tách track dưới (`V2` -> `Auto`, `V1` -> `All Below`) nếu có `>= 2` track dưới, hoặc trả ảnh rỗng/đen cho `Auto` nếu chỉ có `<= 1` track dưới (khóa bằng test `linear_wipe_preset_works_for_single_clip_and_fx_overlay`).

---

## 4. KẾ HOẠCH BÀN GIAO CA KẾ TIẾP (NEXT ACTIONS CHECKLIST)
- [ ] **1. Thực hiện Phase 3 — Đợt 2 (Tầng B1 — Cách 1 trong [filmcraft-effect-migration.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/filmcraft-effect-migration.md)):**
  - Nâng cấp gọn các Atomic Nodes tương ứng (`ColorGrade`, `Keyer`, `DistortLens`, `BlurSharpen`, `CropMask`, `ShapeGenerator`) tái sử dụng các `FxOp` GPU đã có sẵn của FilmCraft (`Levels`, `LeaveColor`, `ColorReplace`, `AscCdl`, `ChannelMix`, `VideoLimiter`, `Extract`, `RoundedCrop`, `DropShadow`, `Gradient`, `Spherize`, `Emboss`, `ChannelBlur`) + đóng gói `.preset.json` vào `assets/presets/`.
  - **Lưu ý trần 700 dòng:** Trước khi thêm vào [node.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/node.rs) (`616` dòng), [signals.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/signals.rs) (`678` dòng), hoặc [node_fx.wgsl](file:///mnt/Data/darkworks/crates/gpu/src/node_fx.wgsl) (`631` dòng), phải tách module helper/shader hoặc báo cáo Người Dùng nếu chạm ngưỡng.
- [ ] **2. Thực hiện Phase 3 — Đợt 3 (Tầng B2):**
  - Mở rộng `TransitionType` cho các chuyển cảnh 2D phổ biến từ `vtransition.rs` (dùng chung `transitions::apply_scaled`) và đóng gói thành `.preset.json` trong `assets/presets/transitions/`.
- [ ] **3. Bước sang Phase 4:**
  - Vello + Cosmic-text Canvas 2D Node, hệ thống Keyframe + `KeyframeCurve`, nối Transform Handles với `Transform2D`, và ẩn `Effects` / `Effect Controls` cũ.
