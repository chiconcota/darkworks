# SỔ BÀN GIAO TIẾN ĐỘ CA KÍP: DARKWORKS (checkpoint.md)
@project: DARKWORKS | @phòng_ban: Node Graph & Canvas 2D | @status: 🟢 Phase 4 (4.1–4.4 Canvas 2D, 4.7 PenMask + Transform2D) + Phase 5.6 Workflow Graph đã nghiệm thu | 🟡 Còn Phase 5.3 (AI Visual, chờ ONNX) + Task 4.8 (Multi-Branch GPU DAG, hoãn có chủ đích)
@session_end: 2026-12-31 | @next_session_focus: Phase 7 (post-milestone docs/release), Task 4.8 nếu còn thời gian, Phase 5.3 khi có network/model ONNX

> Sổ ghi chép bàn giao công việc giữa các phiên làm việc của AI.
> Khi mở phiên mới (`/start_session`), nhân viên đọc file này để nắm tiến độ dở dang trong 3 giây.

---

## 0. TÓM TẮT PHIÊN 2026-12-31 (Phase 4.1–4.4 + 4.7 + 5.6)
- **Đã commit (4 commit, CHƯA PUSH):** `f3ac6a9` (Transform2D handles + `nodeGraph.setParam`), `6548bb8` (PenMask node), `f9b1ee0` (`workflow.runAction`), `8648234` (Canvas 2D generator via Vello + cosmic-text). Origin đang ở `a65b1d9` (v0.2.0).
- **Canvas 2D (Phase 4.1–4.4):** Crate mới `crates/canvas-renderer` (`filmcraft-canvas`) render `CanvasScene` bằng **vello_cpu** (CPU rasterizer) + **cosmic-text** (layout) + **swash** (glyph outlines) → khung premultiplied linear RGBA f32 đúng định dạng `Image`. `CanvasScene`/`CanvasShape`/`CanvasText` nằm ở `darkworks-node-graph-core::canvas` (thuần data, serde cho `project.json`); `DarkNode::Canvas2D` là generator thuần (0 input / 1 texture output), CPU eval arm trong `filmcraft-render`, GPU plan fallback CPU.
- **PenMask (Task 4.7):** `DarkNode::PenMask` vẽ đa giác tự do → alpha matte qua `filmcraft_render::mask::coverage` (nonzero winding), có feather/opacity/invert/closed, UI controls + viewer pins.
- **Transform2D (Task 4.7):** `nodeGraph.setParam` + `transform_node.rs` handles nối Program Monitor.
- **Workflow Graph (Task 5.6):** `workflow.runAction` thực thi `ActionNode` theo `ActionScope` (MarkedInOut/SelectedClips/TrackV1/TrackV2/AllTracks); hành động mẫu bật clip; có thể ghi đè scope qua MCP payload.
- **Test:** canvas-renderer 3 pass; node-graph-core 18 pass; render 302 pass (2 pen_mask + 1 canvas2d mới); engine 922 pass (4 fail pre-existing shortcuts/project_tools — có từ trước, không do phiên này); clippy sạch; workspace check xanh.
- **Hoãn có chủ đích — Task 4.8 Multi-Branch GPU DAG:** CPU path `eval_doc_with_video_input` đã là DAG đầy đủ (textures HashMap + `count_wire_uses` + `take_or_clone_texture` xử lý Garbage Matte, Blend 2-input, Transition, Mask). Nâng GPU path cần refactor lớn `FxStage`/`FxJob`/`LayerFx` (op 2-input, matte texture pool, FxJob lồng) — rủi ro phá 302 render tests; ưu tiên tính năng hơn tối ưu.
- **Chặn — Phase 5.3 AI Face Swap / Rembg (ONNX qua `ort`):** cần GBs model + runtime; infeasible nếu không có network ổn định.

---

## 1. THÔNG TIN NHÁNH GIT & TRẠNG THÁI HIỆN TẠI
- **Nhánh Git:** `main`. 4 commit phiên này (`f3ac6a9`, `6548bb8`, `f9b1ee0`, `8648234`) **chưa push**; origin tại `a65b1d9` (v0.2.0).
- **Môi trường:** Linux x86_64, Pure Rust (`wgpu` + `egui` 0.37 + `egui_snarl` + `vello_cpu` 0.2 + `cosmic-text` 0.19).
- **Kết quả kiểm toán phiên này:**
  - `cargo check --workspace --all-targets`: **PASS** (`0` errors).
  - `cargo clippy -p filmcraft-canvas -p darkworks-node-graph-core -p darkworks-node-graph -p filmcraft-render`: **PASS** (`0` warnings mới).
  - `cargo test -p filmcraft-canvas`: **3 passed** (rect/ellipse/text paint pixels).
  - `cargo test -p darkworks-node-graph-core`: **18 passed**.
  - `cargo test -p filmcraft-render --lib`: **302 passed; 0 failed; 3 ignored**.
  - `cargo test -p filmcraft-engine --lib`: **922 passed; 4 failed; 3 ignored** (4 fail pre-existing: `shortcuts_tests::defaults_follow_the_registry_and_the_premiere_audit`, `shortcuts_tests::list_searches_labels_and_keys`, `shortcuts_tests::custom_presets_persist_export_and_import`, `project_tools::tests::file_edit_clip_menu_order_and_shortcuts_match_premiere` — xác nhận bằng `git stash` là có từ base `a65b1d9`, không do phiên này).

---

## 2. DANH SÁCH FILE THAY ĐỔI TRONG PHIÊN
- **Crate mới `crates/canvas-renderer`:** `Cargo.toml`, `src/lib.rs`, `src/render.rs` (render_scene vello_cpu + cosmic-text + swash), `src/tests.rs`.
- **`darkworks-node-graph-core`:** `src/canvas.rs` (mới, CanvasScene/CanvasShape/CanvasText/CanvasTextAlign), `src/node.rs` (`DarkNode::Canvas2D`), `src/node_methods.rs` (`default_canvas2d`, title, input/output types), `src/lib.rs` (export canvas).
- **`darkworks-node-graph`:** `src/viewer.rs` (Canvas2D pins, input/output count, palette button), `src/node_controls/transform_crop_blend.rs` (canvas_controls + color_edit).
- **`filmcraft-render`:** `Cargo.toml` (+filmcraft-canvas), `src/node_graph.rs` (Canvas2D eval arm), `src/node_graph_tests.rs` (+canvas2d test).
- **`filmcraft-engine`:** `src/workflow.rs` (mới, `workflow.runAction`), `src/lib.rs` (+mod workflow), `src/commands.rs` (+extend workflow commands).
- **Root:** `Cargo.toml` (+filmcraft-canvas, vello_cpu, cosmic-text, swash workspace deps), `Cargo.lock`.

---

## 3. CÁC LỖI / BẪY ĐÃ GIẢI QUYẾT TRONG PHIÊN
1. **`MaskMode` private trong `filmcraft_render::mask`:** `render_pen_mask` không thể dùng `crate::mask::MaskMode`; fix bằng `use filmcraft_project::MaskMode` (project crate public).
2. **`vello_cpu` thiếu pipeline:** `default-features = false` làm mất `u8_pipeline`; bật lại `features = ["std", "u8_pipeline"]`.
3. **API vello/kurbo/cosmic-text/swash lệch:** kurbo `Rect::new` nhận f64 (cast f32→f64); `RoundedRectRadii::from_single_radius`; `Weight(t.weight)` (tuple, không có `new`); `set_text(text, attrs, shaping, None)` (4-arg, không nhận font_system); `GlyphId = u16`; `outline.path().commands()` cần trait `PathData` trong scope; `set_paint` nhận `AlphaColor<Srgb>` thẳng (Into<PaintType>).

---

## 4. KẾ HOẠCH BÀN GIAO CA KẾ TIẾP (NEXT ACTIONS CHECKLIST)
- [ ] **1. Push 4 commit phiên này** sau khi Người Dùng xác nhận (hoặc đóng gói Phase 7 trước).
- [ ] **2. Phase 7 (post-milestone):** cập nhật `system_map.md`, `decision-log.md`, `3-modules/canvas-renderer/architecture.md` (đã tạo nếu chưa), chốt master-plan.
- [ ] **3. Task 4.8 (nếu còn thời gian & Người Dùng đồng ý):** refactor `FxStage`/`FxJob`/`LayerFx` cho op 2-input + matte texture pool — đã hoãn có chủ đích để tránh rủi ro phá 302 render tests.
- [ ] **4. Phase 5.3 (khi có network + model ONNX):** AI Face Swap / Rembg qua `ort`.
