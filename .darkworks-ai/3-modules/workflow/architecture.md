# KIẾN TRÚC: WORKFLOW / AUTOMATION GRAPH (Tách riêng khỏi Effect Node Graph)

@project: DARKWORKS | @module: Workflow / Automation Graph | @status: 🟢 Đợt A + B + C xong (Đợt D AI offline chờ model)

> Đồ thị **tác động Timeline** (cắt/thêm/sửa/xóa clip), chạy **1 lần** ở cấp Project/Timeline qua `Session::execute`, **1 Ctrl+Z** hoàn tác sạch. Không dùng chung `DarkNode`, `NodeGraphDoc`, `DarkworksViewer` hay canvas với Effect Node Graph.

---

## 1. PHÂN TẦNG & FILE

| Tầng | Vị trí | Vai trò |
|---|---|---|
| L0 | `crates/workflow-core` (`darkworks-workflow-core`) | Data model thuần + DAG validator + file `.workflow.json` + builtin nhúng từ `assets/workflows/` |
| L4 | `crates/engine/src/workflow/` | Runner thực thi `WorkflowDoc` (1 transaction Undo) + lệnh `workflow.*` |
| L4 | `crates/engine/src/timeline_crud.rs` | Lệnh timeline mới phục vụ Writer Node (`sequence.splitAtRanges`, `sequence.extractRanges`, `sequence.liftRanges`, `timeline.addMarkers`, `timeline.batchClipProps`) |
| L5 | `crates/ui-egui/src/panels/workflow_graph.rs` + `workflow_graph/` | Panel/tab riêng `PanelKind::WorkflowGraph`: canvas `egui_snarl`, viewer riêng, controls, palette, Save/Load, RUN |
| L5 | `crates/ui-egui/src/panels/timeline/ruler.rs` | Nút `⚙ Workflows` trên thanh công cụ Timeline (1-click chạy `workflow.runPreset`) |
| Assets | `assets/workflows/*.workflow.json` | 4 workflow builtin: `auto_cut_silence`, `close_gaps`, `batch_apply_fx`, `add_text_clip` |

## 2. DATA MODEL (`crates/workflow-core`)

- **Socket kiểu dữ liệu:** `WorkflowSocketType { ClipRef, TimeRanges, AudioBuffer, Transcript, FxPreset, Trigger }` (màu pin qua `color_rgb()`, nhãn qua `label()`).
- **Node (`WorkflowNode`)** — 13 biến thể, 3 nhóm `WorkflowCategory { Reader, Processor, Writer }`:
  - Reader: `TimelineSource { scope: ActionScope }` → `Clips`; `ReadAudio` → `Audio`; `FxPreset { preset_id }` → `Preset`.
  - Processor: `SilenceDetector { threshold_db, min_silence_sec, padding_sec }` (Audio → Ranges, thuần RMS/dB).
  - Writer: `CutRanges { mode: RippleDelete|Lift }`, `SplitAtRanges`, `CloseGaps`, `ApplyFxPreset { chain }`, `ClearClipFx`, `AddOverlayFxClip { name, duration_sec }`, `AddTextClip { text, start_sec, duration_sec }`, `AddMarkers { name }`, `BatchClipProps { enabled, speed, name, gain_db }`.
  - `WorkflowNode::inputs()/outputs()` trả `&'static [WorkflowPin { name, ty, optional }]`; `palette()` trả toàn bộ node với giá trị mặc định cho UI.
- **Doc:** `WorkflowDoc { nodes: Vec<WorkflowNodeEntry { id, pos, node, custom_title }>, wires: Vec<WorkflowWire { out_node, out_pin, in_node, in_pin }> }` với helper `add_node/remove_node/connect/disconnect/source_for_pin/incoming_wires/next_node_id`.
- **Validator (`validate_workflow`):** node id duy nhất, wire trỏ node/pin tồn tại, khớp kiểu socket, mỗi input pin tối đa 1 wire, input không optional phải có wire, không cycle (Kahn, thứ tự ổn định theo id), phải có ≥ 1 Writer. Trả `WorkflowPlan { order }` hoặc `WorkflowError`.
- **File `.workflow.json`:** `WorkflowPreset { format: "darkworks.workflow", version: 1, id, name, description, doc }`; `from_json/from_file/to_json_pretty/validate`; `ensure_workflow_extension`, `sanitize_workflow_filename`; `builtin_workflows()` / `builtin_workflow(id_or_name)` nhúng qua `build.rs` (giống `crates/node-graph-core/build.rs`).

## 3. ENGINE (`crates/engine/src/workflow/`)

- `value.rs` — `RuntimeValue { Clips(Vec<u64>), Ranges(Vec<TimeRange>), Audio(AudioBuffer), Preset(String), Trigger }`; `AudioBuffer { sample_rate, samples }` (mono, runtime only).
- `ops/readers.rs` — `TimelineSource` (chọn clip video theo `ActionScope`), `ReadAudio` (mix sequence theo chunk), `FxPreset`.
- `ops/processors.rs` — `SilenceDetector` (RMS 10ms window → dB → khoảng im lặng + padding, tái sử dụng helper `auto_cut::silence_cuts_from_db`).
- `ops/writers.rs` — Writer Node gọi lại các lệnh lõi `Session::execute`: `sequence.extractRanges`/`liftRanges`/`splitAtRanges`, `sequence.closeGap`, `nodeGraph.applyPresetToClip`/`clearFromClip`/`createOverlayClip`, `graphics.newText`, `timeline.addMarkers`, `timeline.batchClipProps`.
- `runner.rs::run_doc` — `validate_workflow` → chạy node theo topo bên trong **một** `Session::edit_group("Run Workflow", …)`; lỗi giữa chừng rollback toàn bộ.
- `commands.rs` — registry:
  - `workflow.runDoc {"doc":object,"dryRun":bool?}`
  - `workflow.runPreset {"id":str?,"name":str?}`
  - `workflow.validate {"doc":object}` (query)
  - `workflow.list {}` (query — builtin + user)
  - `workflow.save {"name","id"?,"description"?,"doc","path"?}` → `<data_dir>/Workflows/<slug>.workflow.json`
  - `workflow.load {"id"?,"name"?,"path"?}` (query)
  - `workflow.delete {"id"}` (từ chối builtin)
- `timeline_crud.rs` — 5 lệnh timeline mới (journal true, 1 undo step): `sequence.splitAtRanges`, `sequence.extractRanges`, `sequence.liftRanges`, `timeline.addMarkers`, `timeline.batchClipProps`.

## 4. UI (`crates/ui-egui/src/panels/workflow_graph*`)

- `PanelKind::WorkflowGraph` ("Workflow Graph") — tab riêng, có mặt trong workspace `Editing` cạnh `NodeGraph` và `All Panels`.
- `workflow_graph/state.rs` — `WorkflowGraphState` (giữ trong egui temp memory id `darkworks-workflowgraph-state`), Snarl ↔ `WorkflowDoc` (node id = `NodeId.0`), undo/redo local, cache `workflow.list` dùng chung với Timeline.
- `workflow_graph/viewer.rs` — `WorkflowViewer: SnarlViewer<WorkflowNode>` riêng: header theo `WorkflowCategory`, pin màu theo `WorkflowSocketType`, chặn nối sai kiểu/self-loop/trùng dây.
- `workflow_graph/controls.rs` — control cho từng node (ActionScope, RangeEditMode, preset id từ `darkworks_node_graph_core::system_presets()`, text/số, tri-state BatchClipProps).
- `workflow_graph/palette.rs` — menu `➕ Add Node` + context menu chuột phải theo nhóm.
- `workflow_graph/doc_io.rs` + `run.rs` — toolbar `▶ RUN WORKFLOW`, `✔ Validate`, `💾 Save`, `📂 Load` (builtin + user + xóa user), `Clear`, Undo/Redo, zoom/Fit; hiển thị steps/lỗi.
- Timeline 1-click: `⚙ Workflows` trong `draw_top` (`panels/timeline/ruler.rs`) → `workflow.list` (cache) → chọn 1 mục → `workflow.runPreset {"id"}`.

## 5. DỌN `ActionNode` KHỎI EFFECT GRAPH

- `DarkNode::ActionNode` giữ biến thể enum ở trạng thái **deprecated** (chỉ để deserialize `project.json` cũ; ẩn khỏi palette/Quick Search, không có nút RUN, không thực thi).
- `node_controls/transition.rs` hiển thị nhãn "ActionNode (deprecated) — dùng Workflow Graph riêng"; `node_graph_bridge.rs` không còn kích hoạt `workflow.runAction` (lệnh placeholder đã xóa).
- `ActionScope` và preset id (từ `preset_library`) là dữ liệu dùng chung duy nhất giữa 2 graph.

## 6. HOÃN CÓ CHỦ ĐÍCH — Đợt D (AI Offline)

- `WhisperTranscribe`, `TranslateSubtitles`, `AddSubtitleClips` (Workflow) và `Rembg`/`FaceSwap`/`Depth` (Effect, per-frame) chờ model ONNX + network ổn định (Phase 5.3/5C). `WorkflowSocketType::Transcript` đã có sẵn để thêm node mà không phá file cũ.
