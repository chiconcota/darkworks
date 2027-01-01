# SỔ BÀN GIAO TIẾN ĐỘ CA KÍP: DARKWORKS (checkpoint.md)
@project: DARKWORKS | @phòng_ban: Workflow / Automation Graph | @status: 🟢 **Workflow / Automation Graph tách riêng (Đợt A+B+C) hoàn thành** — release **v0.4.0** | 🟡 Còn Phase 5.3 (AI Visual, chờ ONNX) + Task 4.8 (Multi-Branch GPU DAG, hoãn) + Đợt D AI nodes (Whisper/Translate/AddSubtitleClips, chờ model)
@session_end: 2027-01-01 | @next_session_focus: Đợt D AI nodes khi có model ONNX; nghiệm thu UI thực tế; Task 4.8 nếu được duyệt

> Sổ ghi chép bàn giao công việc giữa các phiên làm việc của AI.
> Khi mở phiên mới (`/start_session`), nhân viên đọc file này để nắm tiến độ dở dang trong 3 giây.

---

## 1. THÔNG TIN NHÁNH GIT & TRẠNG THÁI HIỆN TẠI
- **Nhánh Git:** `main`, commit `2c8267c` (`feat(workflow): separate Workflow / Automation Graph …`), base `a3f84eb` (v0.3.0). Đã **push lên `origin/main`** bản **v0.4.0** (bump MINOR `0.3.0 → 0.4.0`: thêm crate + lệnh mới tương thích ngược; chưa tạo tag/GitHub Release).
- **Môi trường:** Linux x86_64, Pure Rust (`wgpu` + `egui` 0.37 + `egui_snarl` + `vello_cpu` 0.2 + `cosmic-text` 0.19).
- **Trạng thái kiểm toán cuối phiên:**
  - `cargo check --workspace --all-targets`: **PASS** (chỉ warning manifest có sẵn `filmcraft-text` unused dep `filmcraft-color`).
  - `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (0 warning).
  - Không còn `.unwrap()/.expect()/panic!` trong code production của crate mới (workspace `deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)`; `.expect` chỉ còn trong `crates/engine/src/workflow/tests.rs` — file test).
  - `cargo xtask layers`: **layers: ok**; `python3 .agents/harness/audit.py`: **0 vi phạm, 0 cảnh báo** (49 file đạt chuẩn < 700 dòng).
  - `cargo build --bin darkworks`: **PASS** (debug 265MB, `darkworks 0.4.0`).
- **Test:** `darkworks-workflow-core` 20 pass; engine `workflow` 11 pass, `timeline_crud` 8 pass, `auto_cut` 4 pass; `darkworks-node-graph` 16 pass; ui-egui `workflow_graph` 2 pass, `dock` 10 pass.
- **Test fail pre-existing (có từ base, KHÔNG phải regression):** engine `shortcuts_tests::*` (3) + `project_tools::tests::file_edit_clip_menu_order_and_shortcuts_match_premiere`; ui-egui `menus::tests::default_menu_items_are_the_shipped_menu_bar` (do `timeline.autoCutSilence` có menu `["Timeline","Clip"]` — top menu `Timeline` không tồn tại từ base), `links::tests::help_menu_items_say_where_they_go`, `panels::tools::tests::tool_hints_follow_the_active_shortcut_and_hide_cleared_keys`.

---

## 2. DANH SÁCH FILE THAY ĐỔI KÈM LIÊN KẾT MARKDOWN

### Crate mới (L0)
- [crates/workflow-core/Cargo.toml](file:///mnt/data/darkworks/crates/workflow-core/Cargo.toml) — package `darkworks-workflow-core`, deps serde/serde_json/thiserror/darkworks-node-graph-core.
- [crates/workflow-core/build.rs](file:///mnt/data/darkworks/crates/workflow-core/build.rs) — nhúng `assets/workflows/*.workflow.json` vào `$OUT_DIR/embedded_workflows.rs`.
- [crates/workflow-core/src/lib.rs](file:///mnt/data/darkworks/crates/workflow-core/src/lib.rs) — re-export API + `ActionScope` từ node-graph-core.
- [crates/workflow-core/src/sockets.rs](file:///mnt/data/darkworks/crates/workflow-core/src/sockets.rs) — `WorkflowSocketType` (ClipRef/TimeRanges/AudioBuffer/Transcript/FxPreset/Trigger), `WorkflowPin`.
- [crates/workflow-core/src/node.rs](file:///mnt/data/darkworks/crates/workflow-core/src/node.rs) — `WorkflowNode` 13 biến thể, `RangeEditMode`, `WorkflowCategory`, pin table, `palette()`, `title/summary/inputs/outputs/is_writer`.
- [crates/workflow-core/src/doc.rs](file:///mnt/data/darkworks/crates/workflow-core/src/doc.rs) — `WorkflowDoc`, `WorkflowNodeEntry`, `WorkflowWire`, add/remove/connect/disconnect/source_for_pin.
- [crates/workflow-core/src/evaluator.rs](file:///mnt/data/darkworks/crates/workflow-core/src/evaluator.rs) — `validate_workflow` (Kahn ổn định, kiểu socket, 1 wire/input, input bắt buộc, phải có Writer), `WorkflowPlan`, `WorkflowError`.
- [crates/workflow-core/src/preset.rs](file:///mnt/data/darkworks/crates/workflow-core/src/preset.rs) — `WorkflowPreset` `.workflow.json` (`darkworks.workflow` v1), `builtin_workflows()/builtin_workflow()`, `ensure_workflow_extension`, `sanitize_workflow_filename`.
- [crates/workflow-core/src/preset_tests.rs](file:///mnt/data/darkworks/crates/workflow-core/src/preset_tests.rs) — 20 unit test.
- [assets/workflows/auto_cut_silence.workflow.json](file:///mnt/data/darkworks/assets/workflows/auto_cut_silence.workflow.json), [close_gaps.workflow.json](file:///mnt/data/darkworks/assets/workflows/close_gaps.workflow.json), [batch_apply_fx.workflow.json](file:///mnt/data/darkworks/assets/workflows/batch_apply_fx.workflow.json), [add_text_clip.workflow.json](file:///mnt/data/darkworks/assets/workflows/add_text_clip.workflow.json) — 4 builtin.

### Engine (L4)
- [crates/engine/src/workflow/mod.rs](file:///mnt/data/darkworks/crates/engine/src/workflow/mod.rs) — `pub mod runner/value/ops/commands`, `pub fn commands()`.
- [crates/engine/src/workflow/value.rs](file:///mnt/data/darkworks/crates/engine/src/workflow/value.rs) — `RuntimeValue`, `AudioBuffer`.
- [crates/engine/src/workflow/runner.rs](file:///mnt/data/darkworks/crates/engine/src/workflow/runner.rs) — `run_doc`: topo trong **một `Session::edit_group`** (1 Undo, rollback khi lỗi).
- [crates/engine/src/workflow/ops/readers.rs](file:///mnt/data/darkworks/crates/engine/src/workflow/ops/readers.rs) — `TimelineSource` (theo `ActionScope`), `ReadAudio` (mix sequence theo chunk), `FxPreset`.
- [crates/engine/src/workflow/ops/processors.rs](file:///mnt/data/darkworks/crates/engine/src/workflow/ops/processors.rs) — `SilenceDetector` (RMS 10ms → dB → ranges + padding, dùng helper `auto_cut::silence_cuts_from_db`).
- [crates/engine/src/workflow/ops/writers.rs](file:///mnt/data/darkworks/crates/engine/src/workflow/ops/writers.rs) — Writer Node gọi lệnh lõi (`sequence.extractRanges`/`liftRanges`/`splitAtRanges`, `sequence.closeGap`, `nodeGraph.applyPresetToClip`/`clearFromClip`/`createOverlayClip`, `graphics.newText`, `timeline.addMarkers`, `timeline.batchClipProps`).
- [crates/engine/src/workflow/commands.rs](file:///mnt/data/darkworks/crates/engine/src/workflow/commands.rs) — `workflow.runDoc/runPreset/validate/list/save/load/delete`.
- [crates/engine/src/workflow/tests.rs](file:///mnt/data/darkworks/crates/engine/src/workflow/tests.rs) — 11 test (1 Undo, dryRun, invalid doc, builtin list, save/load roundtrip…).
- [crates/engine/src/timeline_crud.rs](file:///mnt/data/darkworks/crates/engine/src/timeline_crud.rs) — 5 lệnh timeline mới + 8 test.
- **Xóa:** `crates/engine/src/workflow.rs` (placeholder `workflow.runAction`).
- Sửa: [crates/engine/src/auto_cut.rs](file:///mnt/data/darkworks/crates/engine/src/auto_cut.rs) (helper `silence_cuts_from_db`/`window_samples`, giữ nguyên hành vi), [crates/engine/src/lib.rs](file:///mnt/data/darkworks/crates/engine/src/lib.rs) (+`pub mod timeline_crud`), [crates/engine/src/commands.rs](file:///mnt/data/darkworks/crates/engine/src/commands.rs) (+1 dòng extend), [crates/engine/Cargo.toml](file:///mnt/data/darkworks/crates/engine/Cargo.toml) (+`darkworks-workflow-core`).

### UI (L5)
- [crates/ui-egui/src/panels/workflow_graph.rs](file:///mnt/data/darkworks/crates/ui-egui/src/panels/workflow_graph.rs) — panel `WorkflowGraph` (canvas, empty state, phím tắt).
- [crates/ui-egui/src/panels/workflow_graph/state.rs](file:///mnt/data/darkworks/crates/ui-egui/src/panels/workflow_graph/state.rs) — `WorkflowGraphState` (egui temp memory), Snarl↔`WorkflowDoc`, undo/redo local, cache `workflow.list`.
- [crates/ui-egui/src/panels/workflow_graph/viewer.rs](file:///mnt/data/darkworks/crates/ui-egui/src/panels/workflow_graph/viewer.rs) — `WorkflowViewer: SnarlViewer<WorkflowNode>` riêng.
- [crates/ui-egui/src/panels/workflow_graph/controls.rs](file:///mnt/data/darkworks/crates/ui-egui/src/panels/workflow_graph/controls.rs) — control từng node (ActionScope, RangeEditMode, preset id, tri-state BatchClipProps…).
- [crates/ui-egui/src/panels/workflow_graph/palette.rs](file:///mnt/data/darkworks/crates/ui-egui/src/panels/workflow_graph/palette.rs) — `➕ Add Node` + context menu theo nhóm.
- [crates/ui-egui/src/panels/workflow_graph/doc_io.rs](file:///mnt/data/darkworks/crates/ui-egui/src/panels/workflow_graph/doc_io.rs) — toolbar Save/Load/Validate/RUN/Undo/Redo/zoom.
- [crates/ui-egui/src/panels/workflow_graph/run.rs](file:///mnt/data/darkworks/crates/ui-egui/src/panels/workflow_graph/run.rs) — gọi `workflow.runDoc`/`workflow.validate`, hiển thị steps/lỗi.
- Sửa: [crates/ui-egui/src/dock.rs](file:///mnt/data/darkworks/crates/ui-egui/src/dock.rs) (`PanelKind::WorkflowGraph`, `ALL` 31 phần tử, workspace Editing + All Panels), [crates/ui-egui/src/panels.rs](file:///mnt/data/darkworks/crates/ui-egui/src/panels.rs) (mod + dispatch), [crates/ui-egui/src/panels/timeline/ruler.rs](file:///mnt/data/darkworks/crates/ui-egui/src/panels/timeline/ruler.rs) (nút `⚙ Workflows` 1-click), [crates/ui-egui/Cargo.toml](file:///mnt/data/darkworks/crates/ui-egui/Cargo.toml).

### Dọn ActionNode khỏi Effect Graph
- [crates/ui-egui/src/panels/node_graph_menus.rs](file:///mnt/data/darkworks/crates/ui-egui/src/panels/node_graph_menus.rs), [node_graph_quick_search.rs](file:///mnt/data/darkworks/crates/ui-egui/src/panels/node_graph_quick_search.rs) — bỏ mục ActionNode khỏi palette/Quick Search.
- [crates/node-graph/src/viewer.rs](file:///mnt/data/darkworks/crates/node-graph/src/viewer.rs) — giữ arm hiển thị + comment deprecated (không có palette).
- [crates/node-graph/src/node_controls/transition.rs](file:///mnt/data/darkworks/crates/node-graph/src/node_controls/transition.rs) — bỏ nút RUN/trigger, chỉ còn nhãn deprecated.
- [crates/ui-egui/src/panels/node_graph_bridge.rs](file:///mnt/data/darkworks/crates/ui-egui/src/panels/node_graph_bridge.rs) — bỏ khối trigger `workflow.runAction`.
- (Không xóa `DarkNode::ActionNode`; `crates/render/**` giữ nguyên.)

### Root / xtask / docs
- [Cargo.toml](file:///mnt/data/darkworks/Cargo.toml) — `darkworks-workflow-core` workspace dep + version `0.4.0`; [Cargo.lock](file:///mnt/data/darkworks/Cargo.lock).
- [xtask/src/main.rs](file:///mnt/data/darkworks/xtask/src/main.rs) — `darkworks-workflow-core` L0 + `("canvas", 3)` + edge `render → canvas`.
- [docs/architecture.md](file:///mnt/data/darkworks/docs/architecture.md) — bảng layer/crate (`workflow-core`, `canvas`).
- [.darkworks-ai/3-modules/workflow/architecture.md](file:///mnt/data/darkworks/.darkworks-ai/3-modules/workflow/architecture.md) — module doc mới.
- [.darkworks-ai/3-modules/node-graph/architecture.md](file:///mnt/data/darkworks/.darkworks-ai/3-modules/node-graph/architecture.md) — ActionNode deprecated; [.darkworks-ai/3-modules/ui/architecture.md](file:///mnt/data/darkworks/.darkworks-ai/3-modules/ui/architecture.md) — mục Workflow Graph panel.
- [.darkworks-ai/1-overview/project-managers/workflow-graph-contract.md](file:///mnt/data/darkworks/.darkworks-ai/1-overview/project-managers/workflow-graph-contract.md) — hợp đồng kỹ thuật 4 sub-agent.
- [.darkworks-ai/2-memory/decision-log.md](file:///mnt/data/darkworks/.darkworks-ai/2-memory/decision-log.md) — Quyết định #55.
- [.darkworks-ai/1-overview/system_map.md](file:///mnt/data/darkworks/.darkworks-ai/1-overview/system_map.md) — trạng thái module + nhật ký.
- [.darkworks-ai/2-memory/checkpoint.md](file:///mnt/data/darkworks/.darkworks-ai/2-memory/checkpoint.md) — file này.

---

## 3. CÁC LỖI ĐÃ GIẢI QUYẾT TRONG PHIÊN (RESOLVED ISSUES)
1. **`cargo xtask layers` fail sẵn từ base:** `filmcraft-canvas` (crates/canvas-renderer) chưa có trong `LAYERS` → thêm `("canvas", 3)` + `SAME_LAYER` edge `("render","canvas")` + cập nhật `docs/architecture.md`. Giờ `layers: ok`.
2. **WIP nối UI ActionNode sai hướng:** đã revert 9 file WIP (palette + nút RUN trên `DarkNode::ActionNode` trong Effect Graph), thay bằng hệ Workflow Graph riêng.
3. **Không có node dùng chung giữa 2 graph:** `WorkflowNode` là enum riêng trong `workflow-core`; chỉ dùng chung `ActionScope`, preset id (`preset_library`) và `Session::execute`.
4. **1 Undo sạch:** runner bọc toàn bộ lần chạy trong `Session::edit_group("Run Workflow", …)` — test engine (`run_preset_auto_cut_silence...`) + E2E CLI xác nhận `edit.undo` trả `"undone": "Run Workflow"`.
5. **Panel state không cần sửa `FilmcraftApp`:** `WorkflowGraphState` giữ trong egui temp memory (`darkworks-workflowgraph-state`); cache `workflow.list` id `darkworks-workflow-list-cache` dùng chung panel + toolbar Timeline.
6. **Snarl ↔ WorkflowDoc với node id không liên tiếp:** khi nạp doc phải dựng bảng `doc_id → NodeId` rồi nối wires (có test round-trip).
7. **Placeholder `workflow.runAction` đã xóa:** không còn tham chiếu trong repo (đã grep `runAction` = 0 hit).
8. **No-op an toàn:** `CloseGaps` không có gap → `{"gaps":0,"closed":0}`; `ranges`/`times` rỗng → no-op thành công, không tạo undo step; `BatchClipProps` không có property → Err rõ ràng; `speed` kẹp `[0.01, 100]`.
9. **Lỗi pre-existing ghi nhận (chưa sửa, ngoài phạm vi):** `timeline.autoCutSilence` menu `["Timeline","Clip"]` làm `menus::tests::default_menu_items_are_the_shipped_menu_bar` fail từ base; 3 test ui-egui còn lại + 4 test engine cũng fail từ base.

---

## 4. KẾ HOẠCH BÀN GIAO CA KẾ TIẾP (NEXT ACTIONS CHECKLIST)
- [ ] **1. Nghiệm thu UI thực tế (Người Dùng):** chạy `./target/debug/darkworks` → mở tab **Workflow Graph** → nạp builtin (`Auto Cut Silence`, `Close Gaps`, `Batch Apply FX`, `Add Text Clip`), nối dây, bấm `▶ RUN WORKFLOW`; thử nút `⚙ Workflows` trên toolbar Timeline (1-click). Ghi nhận lỗi UX (nếu có) vào `checkpoint.md` rồi sửa.
- [ ] **2. Đợt D — AI nodes (khi có model ONNX/network ổn định):** thêm `WhisperTranscribe`, `TranslateSubtitles`, `AddSubtitleClips` vào `crates/workflow-core/src/node.rs` (đã có sẵn `WorkflowSocketType::Transcript` để dùng) + ops tương ứng trong `crates/engine/src/workflow/ops/` + writer `AddSubtitleClips` gọi lệnh caption hiện có; `Rembg`/`FaceSwap`/`Depth` (Effect Graph, per-frame) ở Phase 5.3.
- [ ] **3. Task 4.8 — Multi-Branch GPU DAG (nếu Người Dùng duyệt):** refactor `FxStage`/`FxJob`/`LayerFx` cho op 2-input + matte texture pool; CPU path đã là DAG đầy đủ.
- [ ] **4. Dọn dẹp nhỏ (tùy chọn):** sửa menu `timeline.autoCutSilence` thành menu hợp lệ (`["Sequence", …]` hoặc `["Clip"]`) để `menus::tests::default_menu_items_are_the_shipped_menu_bar` xanh; rà 2 test fail còn lại của ui-egui (`links`, `tools`) và 4 test engine pre-existing.
- [ ] **5. Nếu phát hành GitHub Release:** chạy skill `/release-github` (build release binary, tag `v0.4.0`, changelog 3 tầng) — hiện mới bump + commit + push.
