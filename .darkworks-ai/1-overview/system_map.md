# BẢN ĐỒ KIẾN TRÚC TOÀN HỆ THỐNG: DARKWORKS (system_map.md)
@project: DARKWORKS | @type: GPU-Accelerated Node-Driven Video Editor (NLE)
@engine: 100% Pure Rust + wgpu + egui | @base: FilmCraft Architecture | @status: 🟢 Phase 4 (Node Graph DAG, Canvas 2D, Keyframe, PenMask) + **Workflow / Automation Graph tách riêng (`.workflow.json`, 1-click, 1 Undo)** | 🟡 Còn Phase 5.3 (AI Visual, chờ ONNX) + Task 4.8 (Multi-Branch GPU DAG, hoãn)

> **Darkworks** là một trình dựng phim phi tuyến tính (Non-Linear Editor - NLE) thế hệ mới viết hoàn toàn bằng Rust, khắc phục triệt để các điểm yếu cố hữu của Blender VSE (ngốn RAM, khó làm Motion Graphics, thiếu tự động hóa).  
> Phần mềm hoạt động theo triết lý **AI-First, Code-Driven, GPU Native Zero-Copy**, kết hợp mạng lưới **Node Graph (DAG)** và **Canvas 2D Node** vẽ trực tiếp trên GPU.

---

## 1. KHẨU QUYẾT KIẾN TRÚC TỐI THƯỢNG (THE PRIME DIRECTIVES)

1. **Khóa Trần Bộ Nhớ (RAM Cap < 2GB):**
   - Tuyệt đối không lưu hàng ngàn frame đã giải mã vào RAM hệ thống như Blender VSE.
   - Sử dụng bộ đệm vòng (Ring-Buffer LRU cache) giới hạn cứng < 2GB (2048MB); ưu tiên giải mã phần cứng trực tiếp qua VA-API / NVDEC trên Linux và đẩy thẳng frame lên `wgpu::Texture` (Zero-copy).

2. **Dự Án Thuần Văn Bản (Plain-Text State & Hot-Reload):**
   - Toàn bộ trạng thái Timeline, Clips, và sơ đồ hiệu ứng được tuần tự hóa thành file mở: `project.json` và `.preset.json`.
   - File Watcher lắng nghe thay đổi thời gian thực: AI Agent hoặc công cụ ngoài sửa `project.json` ➔ Timeline trên giao diện lập tức cập nhật tức thì mà không cần khởi động lại.

3. **Mạng Lưới Node Graph (DAG) Thay Cho Linear Stack:**
   - Thay thế danh sách hiệu ứng tuần tự (Linear Effect Controls) bằng mạng lưới đồ thị có hướng không chu trình (Directed Acyclic Graph).
   - Cho phép rẽ nhánh, tái sử dụng luồng hình ảnh, kết nối tín hiệu âm thanh (Audio RMS Peak / Pitch) điều khiển thông số video theo thời gian thực (Procedural Motion).
   - Đóng gói toàn bộ cụm Node thành `.preset.json` độc lập (Zero-code extensibility).

4. **Canvas 2D Node Thuần GPU (Không Nhúng Web Browser):**
   - Loại bỏ hoàn toàn việc nhúng Chromium (CEF/WebKit) để tránh ngốn 1GB RAM và nghẽn cổ chai copy pixel (Pixel Readback).
   - Sử dụng **Vello + Cosmic-text** làm một **Generator Node** bên trong Node Graph: vẽ vector, biểu đồ, infographic, phụ đề Karaoke nhảy màu trực tiếp bằng Compute Shader trên VRAM.

5. **AI-First & Agent-Drivable (Sẵn Sàng Cho Antigravity CLI / MCP):**
   - Tích hợp sẵn chuẩn **MCP Server (Model Context Protocol)** nội bộ (`rmcp`) và giao diện dòng lệnh `darkworks-cli`.
   - Mọi thao tác cắt ghép, trích xuất transcript, tạo sub, và bơm hiệu ứng đều được phơi bày (exposed) qua các hàm lệnh chuẩn (`Session::execute`).

6. **Thời Gian Tuyệt Đối (Deterministic Tick-based Time):**
   - Không sử dụng số thực `f64` cho thời gian để tránh sai số lũy tiến.
   - Đồng bộ thời gian theo đơn vị Tick nguyên thủy (`1 giây = 254_016_000_000 ticks`), bảo đảm độ chính xác tuyệt đối theo từng khung hình (Frame-by-Frame).

---

## 2. BẢN ĐỒ CÔNG NGHỆ & TECH STACK (100% PURE RUST)

| Tầng Hệ Thống | Công Nghệ / Crates | Vai Trò & Trách Nhiệm Cụ Thể |
| :--- | :--- | :--- |
| **Giao Diện (UI Layer)** | `egui` + `eframe` | Vẽ toàn bộ 4 phân vùng giao diện 60fps siêu nhẹ, tải tức thì (<0.1s). |
| **Đồ Thị Node (Node Graph)** | `egui_snarl` (hoặc `egui_node_graph2`) | Bảng nối dây tương tác trực quan cho từng Clip/Track; hỗ trợ kéo thả kết nối socket. |
| **Đồ Họa & GPU (Render)** | `wgpu` + `WGSL` Shaders | Quản lý pipeline đồ họa (Vulkan/VAAPI trên Linux), biên dịch cụm Node thành GPU Shader. |
| **2D Canvas (Text & Vector)** | `vello` + `cosmic-text` | Vẽ chữ Karaoke, viền phát sáng, biểu đồ, hình khối 2D bằng Compute Shader thẳng lên GPU Texture. |
| **Giải Mã Media & A/V Sync** | `filmcraft-media` / `platform` (VAAPI) + `cpal` | Giải mã video phần cứng OS native, quản lý Ring-Buffer, đồng bộ âm thanh PipeWire/ALSA. |
| **Âm Thanh Nhanh (Audio AI)**| `symphonia` | Thư viện đọc file âm thanh 100% Rust; phục vụ vẽ Waveform và trích xuất sóng âm cho VAD. |
| **AI Local (VAD & Subtitle)** | `ort` (ONNX) + `whisper-rs` / `moonshine` | Tìm khoảng lặng (Silero VAD) và nhận diện giọng nói tạo timestamp phụ đề hoàn toàn offline. |
| **Mở Rộng & Tự Động Hóa** | `mlua` (LuaJIT) + `rmcp` (MCP Server) | Cho phép viết script Addon ngoài và mở cổng MCP cho Antigravity CLI ra lệnh. |

---

## 3. CẤU TRÚC PHÂN TẦNG CARGO WORKSPACE & QUY CHUẨN `1 MAIN + 1 FOLDER`

```text
darkworks/
├── Cargo.toml                       # Cargo Workspace Root (33+ crates kế thừa FilmCraft + crates Darkworks)
├── AGENTS.md                        # Quy chế & Chỉ dẫn vận hành cho AI Agent
├── .agents/                         # Buồng lái AI Agent (Rules, Skills, Workflows, Harness)
│   ├── harness/                     # Công cụ kiểm toán offline (audit.py, drive_feature.py, run_e2e_audit.py)
│   ├── rules/                       # Thiết quân luật kỹ thuật (improve.md, rust-architect.md, scope-*.md)
│   ├── skills/ & workflows/         # Kịch bản ca kíp (start_session, end_session, debug-workflow)
├── .darkworks-ai/                   # Tủ hồ sơ bộ nhớ 3 ngăn kéo (1-overview, 2-memory, 3-modules)
├── apps/
│   ├── darkworks/                   # Desktop NLE chính (egui + wgpu)
│   └── darkworks-cli/               # Headless CLI & MCP Server
├── crates/                          # Phân tầng L0 -> L5 (kiểm tra bằng `cargo xtask layers`)
│   ├── node-graph-core/             # L0 Thuần dữ liệu (không egui): node.rs (+ node_methods.rs), doc.rs, evaluator.rs, preset*.rs, build.rs
│   ├── project/, time/, frame/, media/, edit/, audio-dsp/, captions/, codecs/, export/, platform/
│   ├── render/src/                  # L2-L3 Compositor: node_graph.rs, nodes.rs + nodes/ (color, blur_distort, video_input, audio_signals, signals, gpu_plan...)
│   ├── gpu/                         # L3 Compute Shaders: build.rs, src/fx.rs, src/node_fx.wgsl (main) + src/node_fx/*.wgsl (common, keyer, color, distort...)
│   ├── engine/                      # L4 Session::execute & Undo/Redo CoW (`node_graph.rs`, `node_graph_presets.rs`)
│   ├── node-graph/                  # L5 egui_snarl UI: viewer.rs, group.rs, history.rs, node_controls*.rs
│   └── ui-egui/src/panels/          # L5 Giao diện 4 phân vùng (Source Bin, Monitor, Node Graph/Library, Timeline)
└── assets/
    ├── presets/                     # Kho System `.preset.json` phân theo nhóm (tự quét qua `node-graph-core/build.rs`)
    └── branding/ & app-icon/        # Bộ nhận diện thương hiệu Darkworks
```

### 3.1. Quy Chuẩn Tổ Chức Module Mở Rộng ("1 File Main + 1 Folder Theo Nhóm")
Để mọi phân hệ mở rộng không bị phình chạm trần `700` dòng hoặc sinh file rời rạc, các module đa nhóm tuân theo mẫu thống nhất: **`<ten>.rs` / `<ten>.wgsl` (file main mỏng chỉ điều phối) + thư mục `<ten>/` chứa từng nhóm chuyên biệt** (khi mở rộng chỉ cần thêm file vào folder):

| Phân hệ | File Main (Điều phối) | Folder Theo Nhóm | Trạng thái |
| :--- | :--- | :--- | :---: |
| **Kho Preset Dữ liệu** | `crates/node-graph-core/build.rs` + `preset_library.rs` | `assets/presets/<category>/*.preset.json` *(tự quét đệ quy)* | 🟢 Đã áp dụng |
| **Render Node Execution** | `crates/render/src/nodes.rs` | `crates/render/src/nodes/` (`color`, `blur_distort`, `video_input`, `audio_signals`, `signals`, `shape`, `text`, `transform_blend`, `gpu_plan`...) | 🟢 Đã áp dụng |
| **GPU Node Compute Shaders** | `crates/gpu/build.rs` + `src/node_fx.wgsl` | `crates/gpu/src/node_fx/` (`common.wgsl`, `keyer.wgsl`, `color.wgsl`, `distort.wgsl`, `stylize.wgsl` — `build.rs` tự quét `*.wgsl` và sinh `dispatch_node_fx_groups`) | 🟢 Đã áp dụng |
| **Node Inspector Controls** | `crates/node-graph/src/node_controls.rs` | `crates/node-graph/src/node_controls/` (`generators`, `color_keyer`, `blur_distort`, `transform_crop_blend`, `transition`) | 🟢 Đã áp dụng |
| **Node Graph UI / Engine / `node_fx_ops`** | `panels/node_graph.rs`, `engine/src/node_graph.rs`, `nodes/node_fx_ops.rs` | Folder con `<ten>/` tương ứng *(gom dần khi chạm tới ở Tầng B / Phase 4–5)* | 🟡 Quy hoạch cuốn chiếu |
| **Phân hệ mới Phase 4–5** | `canvas.rs`, `workflow.rs`, `mcp.rs` | `canvas/`, `workflow/` (+ `assets/workflows/`), `mcp/` *(dựng đúng mẫu ngay từ đầu)* | ⚪ Phase 4–5 |

---

## 4. BẢNG TRẠNG THÁI CÁC MODULE (STATUS BOARD)

| Module / Crate | Trạng Thái | Mô Tả Chức Năng | Mục Tiêu Kế Tiếp |
| :--- | :---: | :--- | :--- |
| **Workspace Setup & Harness** | 🟢 Hoàn Thành | Cargo Workspace root, resolver 2, lints thiết quân luật, apps/darkworks. | Tích hợp thêm xtask nếu cần. |
| **Schema & Project State** | 🟢 Hoàn Thành | `crates/schema`: Tick nguyên thủy, TimeRange, ClipSlice, project.json. | Mở rộng schema cho Preset JSON. |
| **User Interface (4 Panels)** | 🟢 Hoàn Thành | `crates/ui`: Bố cục 4 phân vùng (Bin, Viewport, Inspector, Timeline) 60fps + Video Viewport. | Hoàn thiện phím tắt và phóng to Timeline. |
| **Media Player & Ring-Buffer** | 🟢 Hoàn Thành | `crates/media`: VA-API probe, LRU FrameCache (<2GB RAM), cpal A/V sync, Ffmpeg 1-hour prefetch worker 60 FPS. | Chuẩn bị tích hợp vào Timeline multi-track. |
| **Timeline NLE Core** | 🟢 Hoàn Thành | Trục thời gian egui, cắt (Split), xóa (Ripple Delete / Extract), xóa rỗng (Lift), Mark In/Out Lightworks, quản lý `project.json` Hot-Reload. | Chuẩn bị tích hợp vào Node Graph DAG (Phase 3). |
| **Node Graph Engine (DAG)** | 🟢 Hoàn Thành Phase 3 + Phase 4.5/4.6/4.7 + Phase 5.6 | `crates/node-graph-core` (L0), `egui_snarl`, `Ultra Keyer` Pro (5 mode) + `ColorGrade` (`18/18` Lumetri + `ColorGradeExtra` Levels/CDL/Mix/Balance/Leave/Replace/Limiter) + `node_fx/*.wgsl` (tự quét `build.rs`), Shared Eyedropper, `Transform2D` GPU, `BlurSharpen` (7 mode + `ChannelBlur`), `DistortLens` (`26` mode), `CropMask` (`RoundedCrop`), `ShapeGenerator` (Gradients), `TimeDriver`, `AudioReactor`, **`Transition` (`49/49` `TransitionType`)**, **`149` `.preset.json`**, `Preset Packs` & Auto-Fit Visual Group, **`KeyframeCurve` Node + `NodeGraphDoc.keyframes` (dot-notation, áp ở CPU & GPU)**, `KeyframeTrack` (6 chế độ nội suy), **`PenMask` (matte generator) + `Transform2D` handles (`nodeGraph.setParam`)**, **`ActionNode` deprecated** (ẩn khỏi UI, giữ để đọc `project.json` cũ). | Còn lại Phase 4: Multi-Branch GPU DAG Texture Pool (`Task 4.8`, hoãn có chủ đích — CPU DAG path đã đầy đủ). |
| **Canvas 2D Node (Vello)** | 🟢 Hoàn Thành Phase 4.1–4.4 (commit `8648234`) | `crates/canvas-renderer` (`filmcraft-canvas`): `render_scene` bằng **vello_cpu** (CPU rasterizer) + **cosmic-text** (layout) + **swash** (glyph outline) → premultiplied linear RGBA f32. `DarkNode::Canvas2D` là Generator Node (0 input / 1 texture output), CPU eval arm trong `filmcraft-render`. | Nâng lên vello GPU (`wgpu`) cần device handle ở tầng render; SVG import & Vello Mask Wipe (Task 4.3) chưa làm. |
| **Workflow / Automation Graph** | 🟢 Hoàn Thành Đợt A+B+C (2027-01-01) | **Hệ thống graph riêng tách khỏi Effect Graph:** `crates/workflow-core` (L0: `WorkflowDoc`/`WorkflowNode` 13 biến thể, `WorkflowSocketType`, `validate_workflow` Kahn, `.workflow.json` + 4 builtin `assets/workflows/`), `crates/engine/src/workflow/` (runner 1 `edit_group` → 1 Undo, lệnh `workflow.runDoc/runPreset/validate/list/save/load/delete`), `crates/engine/src/timeline_crud.rs` (split/extract/lift ranges, addMarkers, batchClipProps), UI riêng `PanelKind::WorkflowGraph` + nút `⚙ Workflows` 1-click trên toolbar Timeline. Không node nào dùng chung với Effect Graph. | Đợt D: `WhisperTranscribe`/`TranslateSubtitles`/`AddSubtitleClips` khi có model ONNX. |
| **Automation & MCP** | 🟢 MCP + Auto Cut Silence xong | Cổng MCP `rmcp` (17 tools, `command_list/run/batch`) + `timeline.autoCutSilence` + `sequence.closeGap`; mọi lệnh `workflow.*` tự động phơi ra MCP/CLI. | Mở rộng tool MCP cho Workflow nếu cần. |
| **Local AI & Audio Cut** | 🟡 Auto Cut Silence xong | `Auto Cut Silence` thuần RMS/dB (`mono_rms_peak`/`linear_rms_to_db`, không Silero VAD) giữ FX clip; Whisper/Moonshine subtitle đã có. | Phase 5 (`Task 5.2`–`5.3`): Visual AI (Face Swap / Rembg) chờ model ONNX. |

*Ghi chú ký hiệu trạng thái:* 🔴 Chưa bắt đầu | 🟡 Đang triển khai | 🟢 Hoàn thành nghiệm thu

---

## 5. LỘ TRÌNH TRIỂN KHAI 5 GIAI ĐOẠN (5-STAGE ROADMAP)

```mermaid
flowchart TD
    G1["Giai Đoạn 1: Lõi Player & Quản Lý RAM\n(Load video 1h, RAM < 2GB, phát mượt 60fps)"]
    G2["Giai Đoạn 2: Timeline & Cắt Ghép Cơ Bản\n(Thanh thời gian egui, Razor, Ripple Delete, Hot-Reload project.json)"]
    G3["Giai Đoạn 3: Hệ Thống Node Graph (DAG)\n(egui_snarl, nối dây GPU Texture, xuất/nạp .preset.json)"]
    G4["Giai Đoạn 4: Canvas 2D (Vello), Keyframe & Ẩn Effect Controls Cũ\n(Vello Karaoke/SVG, Keyframe Params & Spline Node, Kho Video Presets)"]
    G5["Giai Đoạn 5: AI Worker, MCP & Xóa Sạch Effects/Effect Controls Cũ\n(Auto Cut Silence, Whisper, Audio/Transition Nodes, Gỡ UI Effects cũ)"]

    G1 --> G2 --> G3 --> G4 --> G5
```

- **Giai đoạn 1 (Tuần 1 - 2):** Khởi tạo khung sườn (tận dụng FilmCraft), kiểm chứng mức RAM < 2GB với video dài 1 tiếng.
- **Giai đoạn 2 (Tuần 3 - 4):** Dựng Timeline cắt ghép cơ bản, Hot-reload qua file `project.json`.
- **Giai đoạn 3 (Tuần 5 - 6):** Nâng cấp hệ thống hiệu ứng thành Node Graph (`egui_snarl`) và kho Preset `.preset.json` lưu sẵn (Export/Import file thật, thay thế dần bảng Effects).
- **Giai đoạn 4 (Tuần 7 - 8):** Gắn Canvas 2D Node (Vello + Cosmic-text) vào mạng lưới Node để tạo hình chữ động / Karaoke, bổ sung hệ thống Keyframe (`Tick` + `KeyframeCurve` Node), nối Transform Handles với `Transform2D`, và ẩn `Video Effects` / `Effect Controls` cũ khỏi giao diện mặc định.
- **Giai đoạn 5 (Tuần 9+):** Tự động hóa bằng AI Local (VAD + Whisper), cổng MCP cho Antigravity CLI, hoàn tất Audio DSP / Edit-Point Transition Nodes và xóa sạch panel `Effects` & `Effect Controls` cũ của FilmCraft.

---

## 6. NHẬT KÝ THAY ĐỔI GẦN NHẤT (RECENT LOGS)

- **2027-01-01 (Workflow / Automation Graph Tách Riêng — Đợt A + B + C):**
  - Thêm crate L0 **`crates/workflow-core`** (`darkworks-workflow-core`): `WorkflowDoc`/`WorkflowNode` (13 biến thể Reader/Processor/Writer), `WorkflowSocketType` (ClipRef/TimeRanges/AudioBuffer/Transcript/FxPreset/Trigger), `validate_workflow` (kiểu socket, 1 wire/input, input bắt buộc, cycle Kahn, phải có Writer), `WorkflowPreset` `.workflow.json` (`darkworks.workflow` v1) + 4 builtin nhúng từ `assets/workflows/` (`auto_cut_silence`, `close_gaps`, `batch_apply_fx`, `add_text_clip`) qua `build.rs`.
  - Thay placeholder `workflow.rs` bằng **`crates/engine/src/workflow/`**: `runner.rs::run_doc` chạy topo trong **một `Session::edit_group`** (1 `Ctrl+Z`), `ops/{readers,processors,writers}.rs` gọi lại lệnh lõi; lệnh `workflow.runDoc/runPreset/validate/list/save/load/delete` (user workflow ở `<data_dir>/Workflows/`). Thêm **`crates/engine/src/timeline_crud.rs`**: `sequence.splitAtRanges`, `sequence.extractRanges`, `sequence.liftRanges`, `timeline.addMarkers`, `timeline.batchClipProps`.
  - UI riêng **`PanelKind::WorkflowGraph`**: `panels/workflow_graph.rs` + `workflow_graph/{state,viewer,controls,palette,doc_io,run}.rs` (viewer `egui_snarl` riêng, không dùng `DarkworksViewer`), Save/Load `.workflow.json`, `▶ RUN WORKFLOW`; nút **`⚙ Workflows`** trên toolbar Timeline (`panels/timeline/ruler.rs`) chạy `workflow.runPreset` 1-click.
  - **`DarkNode::ActionNode` deprecated:** ẩn khỏi palette/Quick Search, bỏ nút RUN + trigger `workflow.runAction` (đã xóa lệnh), giữ biến thể enum cho `project.json` cũ.
  - Sửa `cargo xtask layers` fail sẵn: thêm `("canvas", 3)` + edge `render → canvas` cho `filmcraft-canvas`; cập nhật `docs/architecture.md`.
  - Kiểm toán: workflow-core 20 test, engine workflow 11 + timeline_crud 8 + auto_cut 4, node-graph 16, ui-egui workflow_graph 2 + dock 10 pass; `cargo check/clippy --workspace --all-targets` sạch; `audit.py` 0 vi phạm; `cargo build --bin darkworks` PASS; E2E CLI xác nhận 1 Undo.

- **2026-12-31 (Phase 6.1 + 6.3: Software HEVC/AV1 Encoders & Release v0.2.0):**
  - Thêm `crates/export/src/hevc_av1.rs`: `HevcEncoder`/`Av1Encoder` mirror `H264Encoder` (craft_video pure-Rust, 8-bit Main 4:2:0, `hvcC`/`av1C` sample entries). Đăng ký `hevc_factory`/`av1_factory` trước ProRes; `has_builtin_encoder()` = true → `Format::Hevc`/`Av1` luôn available (software baseline; NVENC/VideoToolbox chèn đầu danh sách thử trước).
  - UI Export: hiện hardware-encoding toggle cho HEVC/AV1 (Auto = hardware trước, Off = software), cho phép CRF (ConstantQp), two-pass vẫn H.264-only; nhãn "Built-in software".
  - Sửa blast radius: nvenc/vt factory tôn trọng `HardwareEncoding::Off`, cập nhật 4 test (`nvenc_hevc_probe`, `nvenc_hevc_export`, `hardware_encode`, `export_ui`). Bump workspace `0.1.0 → 0.2.0` (MINOR, keyframes add-only tương thích ngược).

- **2026-12-31 (Phase 4.5/4.6/4.7 + Phase 5.1/5.5: Keyframe, `KeyframeCurve`, Auto Cut Silence & Ẩn `Effects` Cũ):**
  - Thêm `KeyframeTrack`/`KeyframePoint`/`NodeKeyframeSet` (`crates/node-graph-core/src/keyframe.rs`, 6 chế độ nội suy: Hold/Linear/EaseIn/EaseOut/EaseInOut/Smooth Catmull-Rom) và Node **`DarkNode::KeyframeCurve`** xuất tín hiệu `Scalar` theo thời gian (chế độ `Absolute` / `Normalized01`, loop-repeat), đăng ký trong menu Add Node (snarl + ui-egui).
  - Thêm `NodeGraphDoc.keyframes: BTreeMap<usize, NodeKeyframeSet>` (`#[serde(default)]`, dot-notation `position.x`/`scale`/`opacity`...) và `apply_keyframe_overrides` ghi đè tham số `Transform2D`/`Text`/`Shape`/`Blend`/`CropMask`/`Blur`/`ColorGrade`/`Distort` — áp ở **cả CPU (`eval_doc_with_video_input`) lẫn GPU (`gpu_plan::compile_chain_ops`)**.
  - Thêm lệnh **`timeline.autoCutSilence`** (`crates/engine/src/auto_cut.rs`): quét audio sequence bằng `mono_rms_peak`/`linear_rms_to_db` (không Silero VAD), tìm khoảng dưới `thresholdDb` (-40 dBFS) dài hơn `minSilence` (0.5s), thêm `padding` (0.1s), rồi `edit::transcript::ripple_delete_ranges` cắt & dồn trong 1 bước Undo — giữ nguyên `node_graph` FX trên mảnh còn lại (`split_track_at` clone `TrackItem`).
  - Ẩn panel **`Effects`/`EffectControls`** khỏi workspace mặc định, menu Window & phím tắt Shift+5/Shift+7; workspace **Editing** giờ mở `NodeGraph` + `NodeLibrary` (Nodes & Presets), nút Search mở `NodeLibrary` (`dock.rs`, `menus.rs`, `header.rs`, `app/window.rs`, `panels.rs`).
  - Các file: `node-graph-core/{keyframe,node,node_methods,evaluator,doc,preset,lib}.rs`, `node-graph/{node_controls/generators,viewer,doc,preset,node}.rs`, `render/{node_graph,gpu_plan}.rs`, `engine/auto_cut.rs` + `commands.rs`, `ui-egui/{dock,menus,header,app/window,panels}.rs`.

- **2026-12-04 (Hoàn Thành Phase 3 Tầng B1 + B2: `149` System Presets, `49/49` Transitions, Chuẩn `1 Main + 1 Folder` & Sửa Lỗi Nghiệm Thu GUI):**
  - Chuẩn hóa toàn diện cấu trúc **`1 File Main + 1 Folder Theo Nhóm`**: [gpu/build.rs](file:///mnt/Data/darkworks/crates/gpu/build.rs) tự quét `crates/gpu/src/node_fx/*.wgsl` (`common`, `keyer`, `color`, `distort`, `stylize`); tách [node_controls.rs](file:///mnt/Data/darkworks/crates/node-graph/src/node_controls.rs) thành `node_controls/`; tách `signals.rs` ➔ `video_input.rs` + `audio_signals.rs`; tách `node.rs` ➔ `node_methods.rs` + `node_tests.rs`.
  - Nâng cấp toàn bộ Node **Tầng B1 & Tầng B2**: `Box<ColorGradeExtra>` (`Levels`, `ASC CDL`, `Channel Mix`, `Color Balance`, `Leave/Replace Color`, `Video Limiter`, `Hue Shift`), `KeyerMode::{ColorPass, Extract, TrackMatte}`, `BlurType::ChannelBlur`, `+13 DistortType` (`26` tổng), `ShapeType` Gradients, `CropMask` bo góc (`RoundedCrop`), và `49/49` `TransitionType` (`TransitionRenderParams`), cập nhật Shared Eyedropper cho mọi ô màu mới.
  - Đóng gói thêm **76 `.preset.json` mới** (nâng tổng lên **`149` System Presets**, phủ đủ **`49/49` Transitions**) và đánh dấu `[x]` Đợt 2–3 trong [filmcraft-effect-migration.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/filmcraft-effect-migration.md).
  - Sửa dứt điểm các lỗi phát hiện khi test GUI thực tế: nâng cấp [rounded_crop_card.preset.json](file:///mnt/Data/darkworks/assets/presets/transform-motion/rounded_crop_card.preset.json) dùng 1 node `CropMask` (`corner_radius: 96.0`), sửa lỗi nhân ngược alpha của `apply_track_matte` (`Use Luma`) gây 5 sọc dọc ([color_extra.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/color_extra.rs) + [track_matte.preset.json](file:///mnt/Data/darkworks/assets/presets/keyer-matte/track_matte.preset.json)), truyền `"edge_type = 1"` cho `RoughenEdges` đổi màu viền & thêm checkbox `Alpha Cut Only` ([stylize_fx.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/stylize_fx.rs), [blur_distort.rs](file:///mnt/Data/darkworks/crates/node-graph/src/node_controls/blur_distort.rs)), và sửa lỗi nhân đôi `px_scale` cho `VolumetricRays` ở chế độ preview `1/2` / `1/4` ([stylize_fx.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/stylize_fx.rs)).

- **2026-12-03 (Nghiệm Thu & Sửa Lỗi GUI Tầng A: Auto-Fit `VisualGroup` Thực Tế, Dây Preset Built-in & Định Tuyến `All Below`/`Auto` Cho `Transition`):**
  - Dọn nút `TimeDriver` thừa ở [audio_waveform.preset.json](file:///mnt/Data/darkworks/assets/presets/builtin/audio_waveform.preset.json) và nối `TimeDriver (Vec2 Out)` ➔ `TextGenerator (Pos Mod)` ở [news_ticker.preset.json](file:///mnt/Data/darkworks/assets/presets/builtin/news_ticker.preset.json); nới khoảng cách cột `>= 390px` và khoảng cách dọc trên toàn bộ `73` file `.preset.json`.
  - Đo `Rect` thực tế (Graph Space) từng Node qua `DarkworksViewer::final_node_rect` ([viewer.rs](file:///mnt/Data/darkworks/crates/node-graph/src/viewer.rs), `618d`), loại bỏ giả định cứng `220×160` cho `Ctrl+G`, `Auto-Fit` và `apply_pending_group_fits` ([node_graph_groups.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_groups.rs), `495d`); bổ sung `ensure_preset_visual_group` & `chain_node_graphs_with_label` ([preset.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset.rs), `540d`, tách test sang [preset_tests.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset_tests.rs), `194d`) tự bọc Visual Group mang tên Preset cho cả Replace, Chain & `applyPresetToClip`.
  - Sửa triệt để lỗi `Linear Wipe (2s)` và các Transition Presets bị `Clip A == Clip B` trong [signals.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/signals.rs) (`678d`) và [gpu_plan.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/gpu_plan.rs) (`392d`), khóa hồi quy bằng test `linear_wipe_preset_works_for_single_clip_and_fx_overlay` ([node_graph_tests.rs](file:///mnt/Data/darkworks/crates/render/src/node_graph_tests.rs), `569d`) và commit trọn bộ Tầng A lên `feature/build-preset-library`.

- **2026-12-02 (Ca 2 — `1 Preset = 1 File .preset.json`, Hạ Tầng `Preset Packs`, Lộ Trình Chuyển Giao FilmCraft & Bộ Preset Tầng A):**
  - Lập ma trận kiểm kê đủ `304` `effect_defs()` + `18` `lumetri_presets` theo 4 chặng và danh sách loại bỏ có kiểm soát tại [filmcraft-effect-migration.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/filmcraft-effect-migration.md); nghiệm thu `G1`–`G3` trong [preset-library-browser.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/preset-library-browser.md).
  - Chuyển toàn bộ System Presets sang file `.preset.json` độc lập tại `assets/presets/` (`73` files = `5` Built-in + `18` Color + `50` Micro-FX & Transitions, gồm `24` Preset Tầng A mới) nhúng qua [build.rs](file:///mnt/Data/darkworks/crates/node-graph-core/build.rs) (`59d`), rút gọn [preset_catalog_color.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset_catalog_color.rs) (`9d`), [preset_catalog_fx.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset_catalog_fx.rs) (`9d`) và [preset.rs (node-graph)](file:///mnt/Data/darkworks/crates/node-graph/src/preset.rs) (`109d`).
  - Nâng cấp `NodeGraphPresetDoc` (`id`, `pack`, `aliases`) và `scan_user_presets_recursive` ([node_graph_presets.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_presets.rs), `503d`) hỗ trợ thư mục gói thương mại (`Preset Packs` như `TikTok Pack/*.preset.json`), khóa cứng bằng test `user_preset_packs_scan_recursively_and_delete_safely`.

- **2026-12-02 (Sửa Lỗi Cắt Khung `Nodes & Presets` Browser, Gọn Toolbar `Node Graph` & Chuẩn Bị Chuyển Effect FilmCraft ➔ Preset Effect):**
  - Khắc phục triệt để lỗi Sidebar & Grid trong [node_graph_browser.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_browser.rs) (`645d`) bị bóp chiều cao còn ~64px và xén mép thẻ phải bằng `render_sidebar_and_grid` (`SplitBrowserPane` chia `Rect` tường minh thay `ui.horizontal`), tự cân 1/2/N cột trong `render_virtual_grid`, và cắt tràn chữ bằng `with_clip_rect`.
  - Bỏ menu `📂 Load Preset` trùng lặp và gộp các nút Save/Export/Import rời trên Toolbar `Node Graph` ([node_graph.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph.rs), `648d`) thành **`📚 Gallery`** + menu gọn **`💾 Preset`** ([node_graph_presets.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_presets.rs), `461d`); bổ sung **`🗑 Xóa khỏi thư viện`** cho User Presets ngay trên menu chuột phải của Browser/Gallery (`delete_user_preset_by_id`).

- **2026-12-01 (Hoàn Thiện Core `Task 3.9`: Node & Preset Library Browser, 18/18 Lumetri `ColorGrade` CPU/GPU, Quick Search `Tab` & Sửa Deadlock Khởi Động):**
  - Mở rộng `DarkNode::ColorGrade` chuẩn **18/18 `lumetri_presets`** (`look`, `look_intensity`, `wheel_shadows/midtones/highlights`, `curve_luma/red/green/blue`) với GPU Compute ops `NodeFxOp::ColorLookWheels` + `ColorCurve1D` trong [node_fx.wgsl](file:///mnt/Data/darkworks/crates/gpu/src/node_fx.wgsl) và [color.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/color.rs).
  - Xây dựng lõi catalog L0 ([preset_library.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset_library.rs), [preset_catalog_color.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset_catalog_color.rs), [preset_catalog_fx.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/preset_catalog_fx.rs)), hàm `preview_node_graph_thumbnail` ([preview.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/preview.rs)), và lệnh engine `nodeGraph.applyPresetToClip` ([node_graph_presets.rs](file:///mnt/Data/darkworks/crates/engine/src/node_graph_presets.rs)).
  - Triển khai giao diện responsive `PanelKind::NodeLibrary` + Pop-out Gallery Virtual Scroll ([node_graph_browser.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_browser.rs)), PNG disk cache & Favorites ([node_graph_thumb_cache.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_thumb_cache.rs)), Quick Search `Tab` ([node_graph_quick_search.rs](file:///mnt/Data/darkworks/crates/ui-egui/src/panels/node_graph_quick_search.rs)), và kéo thả Preset lên Canvas / Clip Timeline.
  - Sửa lỗi tự deadlock `std::sync::Mutex` khi bật `NodeGraph` lúc khởi động bằng `collect_all_presets_with_state` và khóa cứng bằng test `node_graph_and_preset_library_render_without_deadlock` ([node_graph_browser_ui.rs](file:///mnt/Data/darkworks/crates/ui-egui/tests/it/node_graph_browser_ui.rs)).

- **2026-11-30 (Quy Hoạch Lại `BlackNode` & Chốt Hướng `Workflow / Automation Graph` Tách Biệt):**
  - Lập hồ sơ thiết kế & kiểm thử đầy đủ cho `BlackNode` tại [black-node-compound.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/black-node-compound.md) và chuyển `BlackNode` hoàn chỉnh sang **Phase 7 (`Task 7.3` — Sau Production)** trong [master-plan-a-z.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/master-plan-a-z.md) (Quyết định #46).
  - Chốt tách `ActionNode` khỏi Effect Node Graph sang kiến trúc **`Workflow / Automation Graph` riêng** (kiểu n8n/ComfyUI truyền `ClipRef`/`TimeRanges`/`Audio`/`Transcript`, đóng gói `.workflow.json` chạy 1-click trên Timeline) và **dời toàn bộ sang Phase 5 (`Task 5.1`, `Task 5.6`)** tại [action-node-automation.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/action-node-automation.md) (Quyết định #47). Phase 3 tập trung **100% Node Effect**, phiên kế tiếp làm **`Task 3.9` (Thư viện Preset — chuyển Effect/Lumetri FilmCraft sang DarkNode `.preset.json`)**.

- **2026-11-29 (Ca 2 — Nâng Cấp `AudioReactor` Beat-Sync Pro & Chuẩn Hóa Helper RMS/dB Cho `Auto Cut Silence`):**
  - Bổ sung `threshold`, `offset`, `decay`, `shake` (`#[serde(default)]`) và cổng ra thứ 3 `Shake Out` (`Scalar`, pin `2`) trên `DarkNode::AudioReactor` ([node.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/node.rs), [evaluator.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/evaluator.rs)); cập nhật `EvaluationContext::pin_scalar_outputs` và `lookup_scalar` để 1 node `AudioReactor` lái đồng thời `Scale Mod` (`Offset = 1.0`), `Pos Mod` (`Shake ±`), và `Rot Mod` (`Shake Out`).
  - Nâng cấp `compute_audio_rms_map` ([signals.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/signals.rs)) sang đường bao nhân quả Attack (`Smooth`) / Release (`Decay`) và export `mono_rms_peak` + `linear_rms_to_db` qua [nodes.rs](file:///mnt/Data/darkworks/crates/render/src/nodes.rs) để làm nền cho `ActionNode -> Auto Cut Silence` thuần RMS/dB (bỏ Silero VAD theo chỉ đạo Giám Đốc).
  - Bổ sung UI controls & pin `Shake Out` trong [viewer.rs](file:///mnt/Data/darkworks/crates/node-graph/src/viewer.rs) và [node_controls.rs](file:///mnt/Data/darkworks/crates/node-graph/src/node_controls.rs); toàn bộ `322` tests (`node-graph-core`, `node-graph`, `render`), `clippy`, `xtask layers`, và `audit.py` đạt 100% PASS.

- **2026-11-29 (Tối Ưu Rules & Buồng Lái AI Agent — Giảm ~61.4% Token `always_on`):**
  - Xóa bản sao trùng `.agents/AGENTS.md` và file đóng băng `.darkworks-ai/2-memory/self-improve.md`.
  - Thu gọn [improve.md](file:///mnt/Data/darkworks/.agents/rules/improve.md) (`1,156` bytes) & [darkworks-system-rules.md](file:///mnt/Data/darkworks/.agents/rules/darkworks-system-rules.md) (`1,764` bytes); chuyển [docs-management.md](file:///mnt/Data/darkworks/.agents/rules/docs-management.md) sang `trigger: model_decision`.
  - Tách bẫy cục bộ sang `trigger: glob` ([scope-render-gpu.md](file:///mnt/Data/darkworks/.agents/rules/scope-render-gpu.md), [scope-node-graph-ui.md](file:///mnt/Data/darkworks/.agents/rules/scope-node-graph-ui.md)) và đồng bộ `start_session`, `end_session`, [AGENTS.md](file:///mnt/Data/darkworks/AGENTS.md); tổng `always_on` giảm từ `41,175` ➔ `15,898` bytes.

- **2026-11-28 (Ca 2 — `TimeDriver` `Clip01` / `Duration`, `Add as FX Clip` Thông Minh & `Transition` Dùng Chung FilmCraft `apply_scaled`):**
  - Thêm `TimeMode::Clip01` (`0.0 -> 1.0` theo `item.duration` via `DagEvaluator::evaluate_signals_for_clip`) và ô `Duration (s)` đồng bộ 2 chiều với `Speed` trên `TimeDriver` (`node_controls.rs`).
  - Nâng cấp `nodeGraph.createOverlayClip` (`NodeGraphDoc::overlay_hint` + `find_transition_overlap`): tự căn FX Clip theo `Mark [In, Out]` > `TimeDriver` > `Overlap` > `2.0s` mặc định cho `Transition` (`5.0s` cho đồ thị khác), trả `durationSec`/`reason` về thanh trạng thái.
  - Chuyển `DarkNode::Transition` sang **Phương án A** dùng chung `vtransition::find_transition` + `crate::transitions::apply_scaled` của FilmCraft (`film_dissolve`, `linear_wipe`, `push`, `iris_round`, `motion_camera`, `dip_to_color`, `blur_dissolve`), hết lỗi thu nhỏ lộ viền xám ở `ZoomPush` và hỗ trợ chuyển 1 clip sang đen. Ghi chú tồn đọng Wipe Vello (`Task 4.3`) & 3D/Optical Flow (`Task 7.2`) vào [master-plan-a-z.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/master-plan-a-z.md).

- **2026-11-28 (Nâng Cấp `Transform2D` 100% GPU `ResampleArea`, `Blend` Nối 1 Dây GPU & Quy Hoạch `CropMask` / `Transform 3D`):**
  - Khắc phục lỗi rớt CPU khi `Blend` mới nối 1 dây (`Background` hoặc `Foreground`, không nối `Mask`) trong `gpu_plan.rs`, bổ sung unit test `single_wired_blend_stays_on_gpu_layers`.
  - Nâng cấp `Transform2D` thêm `Uniform Scale` (`Lock X = Y`), `Skew / Skew Axis`, và `NodeFxOp::ResampleArea` (`OP_NODE_RESAMPLE_AREA = 114` trong `node_fx.wgsl` + `resample_area_cpu` parity 1:1) giúp cả `|Scale| < 0.5` lẫn `Scale Mod` chạy **100% GPU** không còn rớt CPU.
  - Chốt lộ trình trong [master-plan-a-z.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/master-plan-a-z.md): `CropMask` Cách 1 (`Edge Crop` + `Bezier / Pen Mask` trên Monitor + `Matte Out`) vào Phase 4 `Task 4.7`; tách Atomic Node `Transform 3D` (Lightworks 3D DVE) vào Phase 7 `Task 7.1` sau Milestone/Production.
  - Phiên kế tiếp: làm UX `Transition` Node + `TimeDriver` chế độ `Clip01` (`0..1` theo độ dài Clip) + mặc định `2s` cho FX Clip chứa `Transition` để hết phải tự căn thời lượng thủ công.

- **2026-11-27 (`Ultra Keyer` Pro GPU, 14 `NodeFxOp` Compute Shaders, Shared Eyedropper & Tách Domain `gpu_plan.rs`):**
  - Hoàn thành toàn bộ kế hoạch [ultra-keyer-pro-upgrade.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/ultra-keyer-pro-upgrade.md): nâng cấp `DarkNode::Keyer` lên chuẩn Pro (`ChromaKey` / `LumaKey`, `Composite` / `AlphaChannel` / `ColorChannel`, `Pedestal`, `Highlight`, `Shadow`, `Choke`, `Soften`, `Matte Contrast`, `Invert Matte`, `Desaturate`, `Spill Luma`, `Garbage Matte` / `Matte Out`) tương thích ngược `#[serde(default)]`, tách `crates/node-graph-core/src/node_fx_types.rs` (279 dòng).
  - Tách riêng pipeline Compute Shader `crates/gpu/src/node_fx.wgsl` (503 dòng) + `node_fx.rs` (190 dòng) và `crates/render/src/nodes/node_fx_ops.rs` (536 dòng) + `node_fx_distort_cpu.rs` (279 dòng): tăng tốc GPU cho `ChromaKeyPro` (3-pass ping-pong), `LumaKey`, `RadialZoom` và toàn bộ 9 chế độ `DistortLens` còn lại; mở khóa GPU cho cả FilmCraft `ultra_key` (`Relaxed`/`Aggressive`/`Soften`/`Choke`/`AlphaChannel`/`ColorChannel`).
  - Tích hợp **Shared Eyedropper** trên Program Monitor cho cả 4 node chọn màu (`Keyer` auto-bypass khi hút màu, `ColorGrade`, `TextGenerator`, `ShapeGenerator`) cả ở chế độ clip lẫn scratchpad.
  - Sửa lỗi fallback CPU khi clip ở `V2` dùng `VideoInput("V2")` + `Blend(Bg = "V1" | "All Below")` (kể cả khi `V1` trống) và đưa `Add as FX Clip` (`AdjustmentLayer` -> `PlanStep::Adjust`) lên GPU. Tách phần biên dịch `FxOp` ra khỏi `gpu_plan.rs` (còn 369 dòng) về `color.rs`, `blur_distort.rs`, `transform_blend.rs` theo đúng ranh giới miền.

- **2026-11-26 (GPU `OP_CHROMA_KEY`, Biên Dịch `gpu_plan.rs`, Nâng Cấp `BlurSharpen`/`DistortLens` & Lập Kế Hoạch `Ultra Keyer` Pro):**
  - Sửa lỗi `AudioReactor` + `ColorGrade` (`Exp` linear stops + `Exp Mod * 2.5`), Preset 4 (`AudioBeatFlash`), thêm `DataType` trên `Reroute`, snippet `fn fs_main` trên `CustomWgsl`, và kiểm tra tương thích kiểu khi nối dây (`viewer::connect`).
  - Nâng cấp `BlurSharpen` (`dimensions`, `repeat_edge`, `bokeh_sides`, `RadialZoom`) và `DistortLens` (`Twirl`, `FindEdges`, `NoiseGrain`, `TurbulentDisplace` + UI tự ẩn ô thừa), tách `crates/node-graph/src/node_controls_fx.rs`.
  - Triển khai `FxOp::ChromaKey` (`OP_CHROMA_KEY = 37`) trong `fx.wgsl` / `fx.rs` / `gpufx.rs` (Y'CbCr Bt.709 + 1px neighbor choke kẹp biên + spill suppression) và thêm `crates/render/src/nodes/gpu_plan.rs` đưa nhánh tuyến tính `Apply to Clip` lên 100% GPU `LayerFx` (hết lag CPU 87% khi phát `V1` 4K + `V2` green screen). Tối ưu fallback CPU (`take_or_clone_texture`, `recycle_f32`) và tách `node_graph_tests.rs` giữ `node_graph.rs` còn 416 dòng.
  - Lập kế hoạch chuyên biệt hoàn thiện `Ultra Keyer` cho phiên sau tại [ultra-keyer-pro-upgrade.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/ultra-keyer-pro-upgrade.md).

- **2026-11-25 (Ca 2 — Kho Preset `.preset.json` Thật, Nâng Cấp Nhóm A Atomic Nodes & Sửa Lỗi UI/Track Input):**
  - Triển khai `NodeGraphPresetDoc` & `chain_node_graphs` (`crates/node-graph-core/src/preset.rs`), hộp thoại `💾 Save Preset` (lưu vào `<data_dir>/Node Presets/` dùng chung mọi project), `💾 Export .preset.json`, `📥 Import Preset` (chế độ Nháp) và chế độ áp **Thay thế / Nối tiếp (Chain)** tại `crates/ui-egui/src/panels/node_graph_presets.rs`.
  - Nâng cấp toàn bộ Nhóm A Atomic Nodes: `ColorGrade` (bộ Lumetri tonal/split-tone + `Exp Mod`), `BlurSharpen` (Box thật, `threshold`, `Radius Mod`), `DistortLens` (`Mirror`, `Offset`, `Posterize`, `Pixelate`, `feather`), `ShapeGenerator` (`position`, `stroke`, `feather`, `Pos Mod`), `TextGenerator` (`Font` ComboBox từ `filmcraft_text`, `Bold/Italic`, `Align`, `position`, `stroke`, `Pos Mod`), `Transition` (`direction`, `ZoomPush` thật, `DipBlack/White`, `BlurDissolve`), `TimeDriver`/`AudioReactor` (`Vec2 Out`).
  - Sửa `VideoInput` chọn được `Auto`/`All Below`/`V1..V4` (kể cả FX Clip, chống lặp), sửa FX Clip overlay không xóa video V1 bên dưới (`crates/render/src/lib.rs`), sửa `Transform2D` `Scale X/Y`, sửa bố cục `ui.vertical` chống đè chữ trên `TextGenerator` & khoảng đệm nhãn pin trái/phải.
  - Ghi nhận báo lỗi từ Người Dùng cuối phiên: **`Audio Reactor` có vẻ fail khi test thực tế** — bàn giao kiểm tra RCA ở đầu phiên sau.

- **2026-11-25 (Tách Lõi L0, Nối Cầu Node Graph ⇄ Timeline/Render, Sửa 27 Blend Modes, Chống Ghi Đè Clip Khi Tạo FX Mới & Hoạch Định Preset/Keyframe):**
  - Tách crate thuần dữ liệu `crates/node-graph-core` (Layer 0, không `egui`) và nối cầu `NodeGraphDoc` xuống `TrackItem`, `crates/engine` (`nodeGraph.*`), `crates/render` (`node_graph.rs` + phân tách module `crates/render/src/nodes/`) và `crates/gpu/src/custom_wgsl.rs`.
  - Tái thiết kế UI controls theo chiều dọc gọn (`node_controls.rs`), tích hợp Color Picker trên `ColorGrade` (`tint_color`, `tint_amount`), mở rộng đủ 27 chế độ `BlendMode` + bổ sung `ComboBox` cho `Blend`, `ShapeGenerator`, `AudioReactor`, `ActionNode`.
  - Khắc phục triệt để lỗi live-sync ghi đè nhầm FX Clip cũ khi `Load Preset` / `Clear All` / `Reset` bằng `detach_to_scratchpad()`, thêm nút `📝 New Graph (Nháp)` và đổi `⛓ Gỡ` ➔ `🗑 Gỡ khỏi Clip` (`node_graph_bridge.rs`).
  - Bổ sung hệ thống **Keyframe & `KeyframeCurve` Node** vào Phase 4, lộ trình **Thư viện Preset `.preset.json` (Task 3.12)** và kế hoạch **thay thế ➔ xóa sạch `Effects` / `Effect Controls` FilmCraft (Phase 4–5)** kèm Feature Map kiểm thử `DW-06..08` tại `darkworks_node_presets_keyframes_migration.md`.
  - Toàn workspace pass `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo xtask layers`, và `audit.py` (`0` vi phạm `< 700` dòng).

- **2026-11-24 (Hoàn Thiện 100% Bộ Công Cụ Visual Group UX: Inline Rename, Context Menu, Rã Nhóm `Ctrl+Shift+G`, Auto-Fit & Lock Mode):**
  - Tích hợp Inline Rename: Nhấp đúp vào Header Bar hoặc bấm phím tắt `F2` để gõ đổi tên trực tiếp trên Canvas (Enter lưu, Esc hủy).
  - Tích hợp Menu Chuột Phải đầy đủ trên Header Bar: Đổi tên, Bảng màu 6 màu ComfyUI, Auto-Fit, Khóa vị trí, Rã nhóm, Xóa cụm.
  - Phím tắt `Ctrl + Shift + G`: Rã nhóm nhanh (hủy khung nhóm nhưng giữ nguyên toàn bộ Node và dây nối bên trong).
  - Căn vừa tự động (Auto-Fit to Content): Nhấp đúp tay cầm resize hoặc chọn trong menu để khung Group tự động co/dãn ôm khít các Node con (+35px padding lề và chừa 40px không gian Header).
  - Chế độ Khóa vị trí (Lock Mode): Thêm `is_locked: bool` vào `VisualGroup`, hiện icon 🔒 trên Header, vô hiệu hóa việc kéo di chuyển và resize.
  - Tách phân hệ kiến trúc độc lập `crates/ui-egui/src/panels/node_graph_groups.rs` (354 dòng), giữ `node_graph.rs` (520 dòng) luôn đạt chuẩn an toàn `< 700 dòng`.
  - Bộ 13/13 tests tích hợp pass 100%, clippy 0 warning, 0 error, sẵn sàng bước sang Giai đoạn 4.

- **2026-11-23 (Visual Group Ergonomics, Gom Nhóm Nhanh `Ctrl + G`, Kéo Thả Đồng Bộ & Khắc Phục Lỗi Chồng Đè):**
  - Khắc phục triệt để lỗi 2 group tạo mới sinh đè lên nhau tại cùng vị trí `(120, 120)` làm rối chữ `gro[p 2121`. Tự động áp dụng vị trí so le (+50px) và xoay vòng 6 màu sắc ComfyUI.
  - Tích hợp phím tắt `Ctrl + G` (hoặc `Cmd + G`): Tự động tính Bounding Box bao quanh các Node đang chọn (+35px padding) và gom nhanh vào Visual Group với tên mặc định `Group {N}`.
  - Thao tác kéo thả trực tiếp trên Canvas: Kéo Header Bar di chuyển đồng bộ cả Group VÀ toàn bộ Node bên trong; kéo Resize Grip góc dưới phải mở rộng/thu hẹp khung Group.
  - Triệt tiêu hiện tượng trôi canvas khi kéo group bằng cách khóa `to_global.translation` trong `DarkworksViewer::current_transform`.
  - Soạn thảo tài liệu đặc tả ma trận 20 tính năng UX/UI toàn diện cho Visual Group tại `visual_group_ux_specs.md`. Toàn bộ 11 tests pass, file mã nguồn đạt chuẩn an toàn < 700 dòng.

- **2026-11-22 (Hoàn Thành 100% Giai Đoạn 3: Hệ Sinh Thái 18 Atomic Nodes & Kho 5 Built-in Presets Mẫu):**
  - Mở rộng toàn diện `darkworks-node-graph` lên đầy đủ 18 Versatile Atomic Nodes: tích hợp thêm `BlurSharpen` (5 loại blur cũ), `DistortLens` (6 loại biến dạng cũ), `Transition` (30 loại chuyển cảnh cũ).
  - Bổ sung các thông số chuyên nghiệp bản đầy đủ (không chia bản rút gọn): `Invert` và `B&W` trong `ColorGrade`; `Flip H`, `Flip V` và `Anchor` trong `Transform2D`; `Feather` trong `CropMask`; `Spill Suppress` trong `Keyer`.
  - Xây dựng kho 5 Built-in Presets giải quyết trọn vẹn các bài toán thực tế: (1) `News Ticker Banner`, (2) `Continuous Audio Waveform Line (60 FPS)`, (3) `Spotlight Invert`, (4) `Audio Beat Invert Flash`, (5) `Cinematic Soft Glow`.
  - Tích hợp Menu `➕ Add Node` 6 phân khu trực quan và Menu `📂 Load Preset` 1-click tức thì trên Toolbar của `PanelKind::NodeGraph`.
  - Toàn bộ 11 tests tích hợp và 35 dock tests đạt **100% PASS**, kiểm toán `audit.py` đạt chuẩn tuyệt đối (10/10 files < 700 dòng), clippy sạch 0 cảnh báo.
  - Đóng hoàn toàn Giai Đoạn 3 (Phase 3), sẵn sàng bước sang Giai Đoạn 4 (Canvas 2D Node Vello + Cosmic-text).

- **2026-11-22 (Triển Khai Lõi Node Graph DAG & Hệ Sinh Thái Atomic / Black / Action / Code Nodes):**
  - Khởi tạo thành công crate `darkworks-node-graph` (`crates/node-graph`) với 15 biến thể `DarkNode` (Generator, Filter/Compositing, Advanced, ComfyUI Ergonomics).
  - Tích hợp thành công `egui-snarl` và `egui-scale` vào workspace `egui 0.37`, mở rộng docking panel `PanelKind::NodeGraph` trong `crates/ui-egui`.
  - Triển khai bộ duyệt đồ thị `DagEvaluator` với thuật toán Topological Sort (Kahn's Algorithm), phát hiện vòng lặp vô tận (Cycle Detection) và tính toán luồng tín hiệu số (Signal Propagation) thời gian thực.
  - Xây dựng phân hệ `BlackNodeSubgraph` (Compound Subgraph) hỗ trợ đóng gói cụm node, bộc lộ cổng Exposed Pins và xuất/nạp Preset `.preset.json`.
  - Triển khai `WgslParser` (Code Node JIT Shader Reflection) tự động trích xuất các biến `@group(..) @binding(..) var<uniform>` thành các socket điều khiển.
  - Tích hợp bộ công cụ ComfyUI Style: Visual Groups / Backdrop Box có thể đổi màu, kéo dính node con, Sticky Notes và Reroute Dots.
  - Đạt 100% PASS bộ kiểm thử 8 unit tests và 35 dock tests, toàn bộ file mã nguồn tuân thủ trần chuẩn `< 700 dòng`.

- **2026-11-22 (Chuẩn Hóa Thương Hiệu Darkworks, Tinh Chỉnh Header & App Icon Mới):**
  - Gỡ bỏ hoàn toàn nút Discord trên thanh Header bar và các liên kết thừa của ArtCraft; giữ nhãn `Help` phẳng trên Menu Bar cho tài liệu sau này.
  - Chuẩn hóa toàn bộ tên thương hiệu `FilmCraft` ➔ `Darkworks` trên mọi cửa sổ, hộp thoại khôi phục sau crash, lỗi panic, bộ lọc file (`*.fcproj`), menu native và tên dự án mẫu mặc định (`Darkworks – Demo Project`).
  - Thiết kế và tích hợp bộ icon chính thức của Darkworks (Biểu tượng chòm sao Node Graph Play Triangle Neon Cyan/Purple) cho eframe window và Taskbar/Dock desktop Linux (`dev.darkworks.editor.desktop`).
  - Hoàn tất toàn bộ các bài test, nghiệm thu `audit.py` 0 vi phạm trần dòng code, `drive_feature.py -f all` 100% PASS, sẵn sàng bước sang Giai đoạn 3 (Đồ thị DAG Node Graph & 93 Atomic Shaders).

- **2026-11-21 (Hoàn Thành Cấy Ghép Timeline Lightworks UX & Chuẩn Hóa Kiểm Thử 2 Tầng):**
  - Cấy ghép hoàn chỉnh bộ phím tắt Lightworks (`I`, `O`, `P`, `X`, `Z`, `S`, `C`, `Shift+S`) làm preset mặc định `Darkworks Default`.
  - Thiết kế dải sáng Cyan Highlight (`rgba(0, 210, 255, 35)`) bán trong suốt phủ toàn bộ các track trên Timeline cùng 2 mốc ngoặc `[` và `]` trên thước đo Ruler.
  - Chuẩn hóa mô hình kiểm thử 2 tầng: `/e2e_test` (Technical Gate qua `run_e2e_audit.py`) và `/verify-feature` (Feature Acceptance Gate qua `drive_feature.py`).
  - Dọn dẹp triệt để các thư mục rác ngoài chuẩn (`.cursor/`, `.agents/skills/verify-darkworks`), di dời toàn bộ hồ sơ tính năng vào `.darkworks-ai/1-overview/features/`.
  - Nghiệm thu 100% PASS trên cả 3 tính năng FC-01, FC-02, DW-03 và toàn bộ 121 unit/integration tests (`filmcraft-engine`, `filmcraft-edit`).
  - Đóng hoàn toàn Giai Đoạn 2, sẵn sàng bước sang Giai Đoạn 3 (Đồ thị DAG Node Graph & 93 WGSL Shaders).

- **2026-11-21 (Tái Thiết Lập Workspace FilmCraft Foundation & Xóa Sạch Module Updater):**
  - Khắc phục triệt để lỗi lệch hướng: Chuyển toàn bộ 33 crates nền tảng của FilmCraft vào `crates/` gốc, biến `apps/filmcraft` thành `apps/darkworks` và `apps/filmcraft-cli` thành `apps/darkworks-cli`.
  - Kiểm toán và biên dịch 100% thành công: `darkworks --version` trả về `0.1.0`, render frame 1080p bằng `darkworks-cli render` trong 32.5 ms.
  - Cắt bỏ hoàn toàn module updater `craft-update`, `updates_ui` và menu check update để tách rời Darkworks độc lập khỏi server FilmCraft.
  - Khởi tạo Feature Map so sánh nền tảng FilmCraft và đột phá Darkworks tại `feature_map.md` và skill `verify-darkworks`.

- **2026-11-24 (Nghiệm Thu Toàn Diện Visual Group UX, Phím Xóa Delete/Backspace & Tính Năng Undo/Redo Node Graph):**
  - Khắc phục triệt để lỗi không kéo tách được 2 nhóm ra xa nhau bằng cơ chế Strict Containment (`contains_group`), xóa bỏ hoàn toàn hiện tượng Mutual Lock dính chùm khi hai nhóm giao cắt.
  - Nâng cấp tay cầm co giãn Resize Grip lên 32x32px với 3 đường rãnh chéo, diện tích bắt chuột rộng rãi gấp 2.5 lần, thao tác co giãn mượt mà.
  - Khắc phục triệt để Lỗi 01: Group con nằm lồng trong Group cha không tương tác được do vùng chết ảo bounding box thô và thứ tự duyệt Z-order. Thu hẹp `over_node_header` ~26px, duyệt canvas đảo ngược `.rev()`, và tịnh tiến đồng bộ nhóm con khi kéo nhóm cha.
  - Hoàn thiện trọn bộ Visual Group UX theo đặc tả `visual_group_ux_specs.md`: Inline Rename (`F2` / Double Click), Context Menu chuột phải đầy đủ, Phím tắt rã nhóm nhanh `Ctrl + Shift + G` giữ nguyên Node, Căn vừa tự động Auto-Fit ôm khít nội dung, Chế độ khóa vị trí Lock Mode bảo vệ sơ đồ.
  - Kết nối phím tắt xóa dùng chung chuẩn FilmCraft (`Delete` / `Backspace`): Tự động bắt tiêu điểm `app.ui.focused = PanelKind::NodeGraph`, bắt chặn thông minh lệnh `edit.clear` xóa hàng loạt node quét chọn hoặc group đang trỏ chuột, thêm nút `🗑 Delete` trực quan trên thanh toolbar.
  - Tích hợp ngăn xếp lịch sử Undo / Redo (`GraphHistory` & `GraphSnapshot`): Tự động chụp snapshot trước mọi thao tác sửa/xóa, hỗ trợ phím tắt `Ctrl + Z` và `Ctrl + Y` / `Ctrl + Shift + Z`, bổ sung 2 nút `↶ Undo` và `↷ Redo` trên thanh công cụ.
  - Khắc phục triệt để lỗi Node bị mất snapshot khi xóa (`Ctrl + Delete` / `Delete`): Vô hiệu hóa xóa ngầm của `vendor/egui-snarl`, cố định `snarl_canvas_id` qua `SnarlWidget::new().id(...)`, tiêu thụ phím `consume_key` và làm sạch vùng chọn qua `deselect_all_nodes`.
  - Tách module `node_graph_menus.rs` (247 dòng) và `node_graph_groups.rs` (394 dòng), duy trì `node_graph.rs` chỉ 593 dòng (< 700 dòng).
  - Vượt qua 100% 16/16 unit tests, 4/4 feature acceptance verifications, 0 cảnh báo Clippy, 0 vi phạm trần dòng code.

- **2026-11-20 (Chiến Lược Hướng 1, Nghiệm Thu 100% Phase 1 + 2, Undo/Redo & Menu Chuột Phải, Nâng Cấp `audit.py`):**
  - Thống nhất chiến lược Hướng 1: Nền tảng FilmCraft + Timeline Lightworks + Đồ thị DAG Node Graph (`egui_snarl`).
  - Triển khai `HistoryManager` (`crates/ui/src/history.rs`) lưu snapshot `Project` trong RAM, kích hoạt `Ctrl + Z` (Undo) và `Ctrl + Y` / `Ctrl + Shift + Z` (Redo), phân định rõ với phím `Z` đơn lẻ (Lift).
  - Bổ sung phím `Delete` / `Backspace` xóa clip và Menu Chuột Phải (`timeline_menu.rs`) cho Clip (Split, Ripple Delete, Lift, Delete, Mute, Set In/Out).
  - Nâng cấp công cụ kiểm toán trung tâm `audit.py` hỗ trợ cơ chế Vendor Allowlist. Tách `timeline_menu.rs` (100 dòng) giúp toàn bộ 32/32 file mã nguồn Darkworks đạt chuẩn xanh `< 650 dòng`.
  - Chạy master E2E harness `run_e2e_audit.py` vượt qua 100% 7/7 cổng kiểm soát, biên dịch release binary thành công tại `target/release/darkworks`. Sẵn sàng cho Giai đoạn 3 (Node Graph).

- **2026-11-20 (Nghiệm Thu Toàn Diện Giai Đoạn 2: Timeline NLE Core & Cắt Ghép Clips):**
  - Hoàn thành 100% 6 tasks và đạt toàn bộ 7 tiêu chuẩn nghiệm thu DoD 2 trong [phase-2-timeline-nle.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/phase-2-timeline-nle.md).
  - Tích hợp thành công cơ chế Mark In / Mark Out chuẩn Lightworks (phím `I`, `O`, `P`, `X`, `Z`, dải sáng Highlight phủ khắp tracks, kéo 2 mốc `[` / `]`).
  - Triển khai Bộ điều phối Multi-Track Playhead Evaluator (`evaluator.rs`), liên kết Viewport và audio với các clip cắt ghép trên timeline (hiển thị frame đen tại khoảng trống Gap).
  - Trực quan hóa sóng âm thanh (Audio Waveform) màu xanh lục bên trong các clip trên Track Audio A1/A2.
  - Cơ chế File Watcher Hot-Reload `project.json` tự động cập nhật thời gian thực khi file JSON bị chỉnh sửa từ bên ngoài.
  - Vượt qua 100% các cổng kiểm toán E2E, clippy 0 warning, toàn bộ 30 file mã nguồn đều đạt chuẩn `< 700 dòng code`. Bản build release sẵn sàng tại `target/release/darkworks`.

- **2026-11-19 (Phân Tầng Cache 2 Cấp & Thuật Toán Dọn Dẹp O(1) Triệt Tiêu Lỗi Tụt 10 FPS):**
  - Chốt phân tầng bộ nhớ 2 cấp độ: Mức 1 là 1GB (1024MB) cho Video Frame Cache; Mức trần cứng là 2GB (2048MB) cho toàn bộ ứng dụng Darkworks.
  - Nâng cấp thuật toán dọn dẹp bộ đệm sang $O(1)$ vi mô qua `VecDeque` và giải phóng vùng nhớ byte hoàn toàn ngoài khóa `Mutex`, triệt tiêu triệt để hiện tượng tụt 10 FPS khi chạm trần RAM.
  - Cập nhật hiển thị trạng thái RAM trên Menu Bar: `RAM: XMB / YMB (2GB Cap)` đổi màu xanh/vàng/đỏ thời gian thực.
- **2026-11-19 (Nghiệm thu Giai đoạn 1 & Nâng cấp Luồng Prefetch 60 FPS Video 1 Tiếng):**
  - Tải và tích hợp video mẫu 1 tiếng `tropical_paradise_1hour.mp4` (254.7MB, 108.001 frames) vào project.
  - Khắc phục triệt để hiện tượng tụt FPS (từ 5-11 FPS) bằng cách đưa cơ chế giải mã sang luồng ngầm `run_prefetch_loop` thông qua streaming pipe FFmpeg độc lập.
  - Duy trì vững chắc 60 FPS trong Viewport, mức RAM duy trì ở mức ~250MB (dưới trần cứng 2048MB).
  - Hoàn tất 100% tiêu chí nghiệm thu (DoD) của Giai đoạn 1 (Phase 1 Media Player).
- **2026-11-19 (Khởi tạo dự án Darkworks & Chuẩn hóa Buồng lái AI Agent):**
  - Sao chép và tái cấu trúc hệ thống buồng lái AI Agent từ Skaaa sang Darkworks.
  - Chuẩn hóa buồng lái về duy nhất một thư mục `.agents/` và đổi tên bộ nhớ thành `.darkworks-ai/` với 3 ngăn kéo chuẩn (`1-overview`, `2-memory`, `3-modules`).
  - Thiết lập hồ sơ kiến trúc tổng thể `system_map.md` dựa trên bản thiết kế NLE 100% Rust + Node Graph + Canvas GPU.
  - Chuyển đổi toàn diện Rules sang Rust: `rust-architect.md`, `darkworks-system-rules.md`, `docs-management.md`, và `improve.md` (always-on).
  - Tinh gọn Skills: Loại bỏ các skill web agency, chỉ giữ 4 skill dev cốt lõi (`start_session`, `end_session`, `debug-workflow`, `release-github`).
  - Khởi tạo kế hoạch chi tiết Giai đoạn 1 tại `1-overview/project-managers/phase-1-media-player.md`.
  - Clone nguyên bản kho mã nguồn tham khảo `storytold/filmcraft` vào `reference/filmcraft` và thiết lập `.gitignore` cách ly an toàn.
