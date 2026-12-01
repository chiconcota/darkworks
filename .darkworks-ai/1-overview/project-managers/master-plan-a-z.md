# BẢN KẾ HOẠCH TỔNG THỂ TOÀN DỰ ÁN: DARKWORKS (master-plan-a-z.md)
@project: DARKWORKS (GPU-Accelerated Node-Driven Video Editor)
@authority: Người Dùng (Giám Đốc Dự Án) | @status: 🟢 Hoàn Thành Giai Đoạn 2 (Timeline Lightworks UX) -> Sẵn Sàng Giai Đoạn 3 (Node Graph)
@architecture: Rust Cargo Workspace (33 Crates Lõi + apps/darkworks + apps/darkworks-cli)
@engine: wgpu + egui + egui_snarl + vello | @ram_cap: Khóa cứng < 2GB | @audio_clock: cpal

> **Mục tiêu tài liệu:** Bản kế hoạch tác chiến trung tâm định hình toàn bộ lộ trình phát triển Darkworks theo **Định Hướng 1: Kế thừa 100% nền tảng NLE chuyên nghiệp của FilmCraft, cấy ghép trải nghiệm biên tập đỉnh cao của Lightworks và thay thế Linear Effect Stack bằng Đồ thị DAG Node Graph**.  
> Lộ trình chia làm 6 Giai đoạn (Phases) tuần tự, tập trung tối đa hỏa lực vào giá trị cốt lõi độc nhất (Lightworks UX + Node Graph + Vello Canvas).

---

## 🗺️ TỔNG QUAN LỘ TRÌNH 6 GIAI ĐOẠN (A - Z ROADMAP)

```mermaid
flowchart TD
    P1["🟢 GIAI ĐOẠN 1: TIẾP NHẬN NỀN TẢNG FILMCRAFT & KHÓA TRẦN RAM\n(Workspace 33 Crates, VA-API Linux Zero-Copy, A/V Clock cpal, Xóa Updater)"]
    P2["🟢 GIAI ĐOẠN 2: CẤY GHÉP TIMELINE LIGHTWORKS CHUẨN MỰC\n(Mark In/Out I-O-P, Extract X, Lift Z, Split S, Dải Cyan Highlight Toàn Track)"]
    P3["🟡 GIAI ĐOẠN 3: ĐỒ THỊ DAG NODE GRAPH, 93 SHADERS & KHO PRESET .preset.json\n(egui_snarl DAG, 18 Atomic Nodes, Audio Motion, Thư viện Preset lưu sẵn)"]
    P4["⚪ GIAI ĐOẠN 4: VELLO CANVAS 2D, KEYFRAME & ẨN EFFECT CONTROLS CŨ\n(Vello Karaoke/SVG, Keyframe Params & Spline Node, Transform Handles -> Transform2D)"]
    P5["⚪ GIAI ĐOẠN 5: AI LOCAL, MCP & XÓA SẠCH EFFECTS / EFFECT CONTROLS CŨ\n(Silero VAD, Whisper, rmcp CLI, Audio/Transition Nodes, Xóa Panel Effects cũ)"]
    P6["⚪ GIAI ĐOẠN 6: EXPORT PIPELINE, TỐI ƯU & PHÁT HÀNH\n(Xuất MP4 H.264/ProRes phần cứng, Đóng gói Linux AppImage / Release)"]

    P1 --> P2 --> P3 --> P4 --> P5 --> P6
```

---

## 🟢 GIAI ĐOẠN 1: TIẾP NHẬN NỀN TẢNG FILMCRAFT & KHÓA TRẦN RAM (PHASE 1)
**Trạng thái:** 🟢 **HOÀN THÀNH 100% (2026-11-21)**  
**Mục tiêu:** Kế thừa toàn bộ hệ thống giải mã đa phương tiện, phát video phần cứng 60fps, hệ thống Undo/Redo và quản lý dự án có sẵn của FilmCraft; loại bỏ hoàn toàn mã nguồn updater ngoại lai; khóa trần bộ nhớ RAM `< 2GB`.

- [x] **Task 1.1 [Cấu Trúc Workspace Chuẩn Mực]:**
  - Tích hợp toàn bộ 33 crates nền tảng vào `crates/*` (`crates/media`, `platform`, `codecs`, `render`, `engine`, `project`, `edit`, `time`, `ui-egui`, v.v.).
  - Thiết lập 2 ứng dụng thực thi chính: `apps/darkworks` (Desktop NLE) và `apps/darkworks-cli` (Headless Engine & MCP Server).
- [x] **Task 1.2 [Lõi Giải Mã Phần Cứng OS Native]:**
  - Kế thừa `crates/platform` & `crates/media` giải mã video phần cứng (Linux VA-API / NVDEC), đẩy khung hình trực tiếp lên `wgpu::Texture` (Zero-copy GPU).
- [x] **Task 1.3 [Khóa Trần RAM < 2GB]:**
  - Kế thừa bộ đệm `FrameCache` LRU Ring-Buffer kiểm soát dung lượng khung hình giải mã luôn dưới 2GB RAM.
- [x] **Task 1.4 [A/V Clock Sync Master]:**
  - Kế thừa engine âm thanh `cpal` đồng bộ A/V qua PipeWire/ALSA với Audio Clock làm Master.
- [x] **Task 1.5 [Hệ Thống Undo / Redo Toàn Cục]:**
  - Kế thừa cơ chế `Arc<Project>` Copy-on-Write từ `crates/engine`: mọi thao tác qua `Session::execute` đều tự động lưu snapshot, bấm `Ctrl + Z` (Undo) và `Ctrl + Y` (Redo) tức thì mà không tốn RAM.
- [x] **Task 1.6 [Cắt Bỏ Triệt Để Updater Ngoại Lai]:**
  - Xóa vĩnh viễn dependency `craft-update`, xóa popup modal cập nhật `FilmCraft 0.20.1`, tách rời Darkworks độc lập 100%.
- [x] **Task 1.7 [Nghiệm Thu Bản Build & Render Frame]:**
  - Biên dịch thành công 100% `cargo check --workspace` và `cargo build --bin darkworks`.
  - Kiểm chứng `darkworks-cli render` trích xuất frame 1080p trong **32.5 ms**.

---

## 🟢 GIAI ĐOẠN 2: CẤY GHÉP TIMELINE LIGHTWORKS CHUẨN MỰC (PHASE 2)
**Trạng thái:** 🟢 **HOÀN THÀNH 100% (2026-11-21)**  
**Mục tiêu:** Cấy ghép triết lý biên tập đỉnh cao của **Lightworks** vào Timeline chuyên nghiệp của Darkworks: cơ chế Mark & Park (In/Out), bộ phím tắt tốc độ cao (`I`, `O`, `P`, `X`, `Z`, `S`), và dải màu Cyan highlight phủ toàn bộ chiều dọc các track.

- [x] **Task 2.1 [Preset Phím Tắt Chuẩn Lightworks Mặc Định]:**
  - Cập nhật trong `crates/engine/src/shortcut_presets.rs`: đưa preset `DARKWORKS` thành cấu hình mặc định:
    - **`I`**: Đánh dấu **Mark In** (`markers.markIn`).
    - **`O`**: Đánh dấu **Mark Out** (`markers.markOut`).
    - **`P`**: Xóa cả 2 mốc (**Clear In/Out** — `markers.clearInOut`).
    - **`X`**: **Extract** (`sequence.extract` — Xóa dồn đoạn giữa In và Out, dồn timeline về trước).
    - **`Z`**: **Lift** (`sequence.lift` — Xóa rỗng đoạn giữa In và Out, giữ nguyên khoảng trống Gap).
    - **`S`** hoặc **`C`**: **Razor Split** (`sequence.addEdit` — Cắt clip ngay tại vị trí Playhead).
    - **`Shift+S`**: Bật/tắt hít mép timeline (`sequence.snap`).
- [x] **Task 2.2 [Trực Quan Hóa Dải Sáng Cyan Chuẩn Lightworks]:**
  - Trong `crates/ui-egui/src/panels/timeline/ruler.rs` và `timeline.rs`:
    - Vẽ dải phủ màu Cyan highlight mờ (`egui::Color32::from_rgba_unmultiplied(0, 210, 255, 35)`) phủ xuyên suốt toàn bộ chiều cao của các Track giữa mốc In và Out.
    - Vẽ 2 laser line biên độ Cyan tại In và Out.
    - Vẽ 2 mốc ngoặc vuông `[` (In) và `]` (Out) màu Cyan nổi bật trên thanh Ruler.
- [x] **Task 2.3 [Xử Lý Khoảng Trống Gap & Kiểm Thử Thao Tác Cắt Ghép]:**
  - Kiểm chứng Playhead khi di chuyển qua vùng Gap (không có clip) xuất frame đen chuẩn NLE trên Viewport.
  - Kiểm chứng thao tác phím `X` (Extract) và `Z` (Lift) có thể hoàn tác ngay lập tức bằng `Ctrl + Z`.
  - Bộ kiểm thử tự động `drive_feature.py -f lightworks` vượt qua 100% kiểm chứng.
- **Tiêu chuẩn nghiệm thu (DoD 2):** Đánh dấu In/Out bằng `I` và `O`, dải sáng Cyan hiện rõ ràng xuyên suốt các track; bấm `X` xóa dồn vùng chọn, bấm `Z` xóa giữ chỗ; bấm `S` cắt clip; bấm `Ctrl + Z` hoàn tác lệnh cắt/xóa ngay lập tức.

---

## ⚪ GIAI ĐOẠN 3: ĐỒ THỊ DAG NODE GRAPH, BLACK NODE, ACTION NODE & CODE NODE (PHASE 3) - TRỌNG TÂM CỐT LÕI
**Trạng thái:** 🟡 **SẴN SÀNG TRIỂN KHAI**  
**Mục tiêu:** **Cách mạng hóa hệ thống hiệu ứng** — Khai tử danh sách `effects: Vec<EffectInstance>` tuyến tính tuần tự của Premiere/FilmCraft gốc, thay thế bằng Đồ thị DAG Node Graph (`egui_snarl`), hệ sinh thái 10+ Atomic Nodes, Black Node (Compound FX Layer), Action Node (Workflow Automation), ComfyUI Canvas Ergonomics, Code Node (Custom WGSL JIT) và 93 WGSL Shaders.

- [ ] **Task 3.1 [Khởi Tạo Crate `crates/node-graph` & Snarl Canvas UI]:**
  - Tích hợp `egui_snarl` vào UI Darkworks, dựng panel Node Graph trực quan (kéo thả socket, dây cong Bézier, zoom/pan canvas vô cực).
  - Tích hợp công cụ ComfyUI Style: Visual Group/Backdrop, Sticky Note, Reroute Dot, Snap-to-Grid, Minimap.
- [ ] **Task 3.2 [Schema Đồ Thị & Hệ Thống Sockets/Pins]:**
  - Định nghĩa các kiểu Socket: Texture (Xanh lam), AudioFloat (Xanh lá), Scalar/Vector (Vàng), ActionFlow (Tím).
  - Tách bạch cổng nguồn Video: `Track V1`, `Track V2`, `All Below` và định tuyến Background/Foreground trên Blend Node.
  - Xây dựng cơ chế serialization/deserialization đồ thị sang `.preset.json`.
- [ ] **Task 3.3 [Hệ Sinh Thái 10+ Atomic Nodes Nền Tảng]:**
  - `Node Video Source`: Đầu vào hình ảnh từ Clip trên Timeline tại Playhead.
  - `Node Text Generator`: Sinh chữ động dựa trên `crates/text`, xuất texture RGBA có alpha.
  - `Node Shape / Solid`: Vẽ nền hộp bo góc, solid matte cho banner/lower-third.
  - `Node Time / Speed Driver`: Bộ đếm thời gian, tốc độ cuộn ngang Ticker/Marquee, sóng LFO.
  - `Node Crop / Mask`: Cắt xén vùng hiển thị.
  - `Node Transform 2D`: Vị trí X/Y, Scale X/Y + `Uniform Scale` (khóa X=Y), Rotation, `Skew` / `Skew Axis`, Anchor point, Opacity, `Flip H/V`; chạy 100% GPU kể cả khi thu nhỏ `< 0.5` (`ResampleArea`) hoặc nối `Scale Mod`.
  - `Node Blend / Mix`: Hòa trộn 2 luồng hình ảnh với 26 chế độ blend (Multiply, Screen, Overlay...).
  - `Node Color Grade`: Chỉnh màu cơ bản (Exposure, Contrast, Temp, Tint, Saturation).
  - `Node Keyer`: Tách phông xanh Ultra Key thời gian thực.
  - `Node AudioReactor`: Trích xuất sóng âm Peak RMS điều khiển rung nảy thông số.
  - `Node Output`: Đầu ra cuối cùng đẩy thẳng lên Viewport / Render Buffer.
- [x] **Task 3.4 [⬛ Black Node — Đã Quy Hoạch Sang Phase 7 (`Task 7.3`)]:**
  - Khung dữ liệu `DarkNode::BlackNode` + prototype `BlackNodeSubgraph` giữ nguyên tương thích; phần đóng gói động (`Collapse/Unpack`), `Dynamic ExposedPort`, Drill-down & Render Flatten được chuyển sang **`Task 7.3` (Phase 7 — Sau Production)** tại [black-node-compound.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/black-node-compound.md) (Phase 3–6 dùng `VisualGroup` + `.preset.json` ở `Task 3.8` / `Task 3.9`).
- [x] **Task 3.5 [⚡ Topological DAG Evaluator & `ActionNode` ApplyScope Cơ Bản]:**
  - Đã hoàn thành bộ duyệt đồ thị phi chu trình Topological Sort phát hiện vòng lặp (`DagEvaluator`, `CycleDetected`) và `ActionNode` áp dụng `ApplyScope` (`MarkedInOut`, `SelectedClips`, `TrackV1/V2`, `AllTracks`) qua `Session::execute`.
  - Phần mở rộng **`Workflow / Automation Graph` tách biệt** (Cắt/Thêm/Sửa/Xóa Timeline, `Auto Cut Silence`, `.workflow.json`) đã dời sang **Phase 5 (`Task 5.6`)** tại [action-node-automation.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/action-node-automation.md) để Phase 3 tập trung 100% **Node Effect**.
- [ ] **Task 3.6 [💻 Triển Khai Code Node (Custom WGSL JIT & Script Node)]:**
  - `Custom WGSL Shader Node`: Viết code shader trực tiếp trong node, wgpu JIT compile < 2ms, Hot-reload 60fps, tự động sinh Socket từ biến uniform. Sẵn sàng cho AI Agent bơm code shader.
  - `Script Action Node`: Chạy Lua script qua `crates/plugin-host` (`mlua`) cho tự động hóa batch logic.
- [ ] **Task 3.7 [Chuyển Đổi 93 WGSL Shaders & Thay Thế Effect Controls]:**
  - Đóng gói toàn bộ 93 file Shader WGSL từ `crates/render` thành catalog Atomic Nodes chuẩn.
  - Thay thế bảng Effect Controls cũ của Premiere bằng Node Graph Panel & Node Inspector.
- [x] **Task 3.8 [Kho Preset `.preset.json` Thật (Export / Import / Thư Viện Preset Lưu Sẵn)]:**
  - Đã chuẩn hóa `NodeGraphPresetDoc` (đầy đủ `nodes`, `pos`, `custom_title`, `wires`, `groups`), `💾 Save Preset` vào thư mục `<data_dir>/Node Presets/` dùng chung giữa các project, `💾 Export .preset.json`, `📥 Import Preset` và chế độ **Replace / Chain**.
- [ ] **Task 3.9 [Node & Preset Library Browser (Tìm kiếm, Lọc, Thumbnail Preview & Kéo-Thả)]:**
  - Kế hoạch chi tiết & checklist triển khai lưu tại [preset-library-browser.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/preset-library-browser.md).
  - Thay menu thả xuống nhỏ bằng **Node & Preset Library Browser** (Search bar, Category chips, Favorites, lưới Thumbnail xem trước tự render qua Node Graph, Quick Search `Tab` trên Canvas).
  - Chuyển `lumetri_presets` sang `ColorGrade` Presets (giữ thumbnail preview) và đóng gói Micro-Presets từ các Atomic Nodes, hỗ trợ kéo thả thẳng lên Clip trên Timeline.
- **Tiêu chuẩn nghiệm thu (DoD 3):** Mở panel Node Graph 60fps; tạo dải News Ticker (nền xanh, chữ đen, chạy góc dưới) mượt mà 60fps; phân lập effect trên V1 và V2 đè lên trên; Export/Import file `.preset.json` giữ nguyên 100% dây nối & vị trí node; nhấn Run trên Action Node áp effect hàng loạt vùng In/Out; gõ code WGSL trong Custom Shader Node JIT compile hiển thị tức thì; RAM luôn `< 2GB` và file `< 700 dòng`.

---

## ⚪ GIAI ĐOẠN 4: CANVAS 2D NODE THUẦN GPU (VELLO) & HỆ THỐNG KEYFRAME NODE GRAPH (PHASE 4)
**Trạng thái:** ⚪ **CHỜ TRIỂN KHAI**  
**Mục tiêu:** Đưa engine đồ họa vector Vello + Cosmic-text vào mạng lưới Node Graph để tạo chữ Karaoke nhảy màu, biểu đồ, infographic vẽ trực tiếp bằng Compute Shader trên VRAM GPU (Zero-Copy), không nhúng Web Browser tiết kiệm 1GB RAM; đồng thời bổ sung **Hệ thống Keyframe & `KeyframeCurve` Node** theo `Tick` để kiểm soát chính xác hoạt ảnh theo thời gian song song với Procedural Motion.

- [ ] **Task 4.1 [Vello Compute Pipeline]:**
  - Tích hợp `vello` và `cosmic-text` làm Generator Node trong đồ thị Node Graph, render vector thẳng sang `wgpu::Texture` (đưa cả `TextGenerator` & `ShapeGenerator` từ CPU rasterizer lên Compute Shader GPU).
- [ ] **Task 4.2 [Node Text & Subtitle Karaoke]:**
  - Node văn bản: Chọn font, kích cỡ, màu sắc, viền nét (stroke), căn lề.
  - Chế độ Karaoke: Đổi màu từng chữ theo nhịp giọng nói dựa trên đơn vị `Tick`.
- [ ] **Task 4.3 [Node Shape & Vector (SVG)]:**
  - Node vẽ vector: Chữ nhật bo góc, hình tròn, đa giác, nạp file `.svg` sắc nét vô cực ở mọi độ phân giải.
  - **Tồn đọng Transition (Wipe hình học & viền phát sáng):** Dùng Vello sinh Mask vector phức tạp (`Clock Wipe`, `Star Wipe`, `Shape Dissolve`, hình tim, chữ làm mask) cắm vào `Blend` / `BlurSharpen (BokehBloom)` để tạo hiệu ứng chuyển cảnh đồ họa sắc nét trên GPU.
- [ ] **Task 4.4 [Node Canvas Composite]:**
  - Gom cụm chữ, hình khối và thanh viền thành cụm đồ họa hoàn chỉnh (Lower-third tin tức, bảng phụ đề).
- [ ] **Task 4.5 [Keyframe Trực Tiếp Trên Tham Số Node (`DarkNode` Keyframing)]:**
  - Mở rộng `crates/node-graph-core` với cấu trúc `NodeKeyframeTrack` (lưu mốc theo `Tick` nguyên thủy, chế độ nội suy `Hold`, `Linear`, `EaseIn`, `EaseOut`, `EaseInOut` / Cubic Bezier, mặc định `#[serde(default)]` giữ tương thích ngược 100% với `project.json` & `.preset.json` cũ).
  - Hỗ trợ đặt/xóa/nhảy mốc keyframe (`◀ ◆ ▶`) ngay trên UI của các tham số chính (`Transform2D`, `ColorGrade`, `BlurSharpen`, `DistortLens`, `CropMask`, `Blend`, `TextGenerator`, `ShapeGenerator`) đồng bộ theo vị trí Playhead trên Timeline và hỗ trợ Undo/Redo.
- [ ] **Task 4.6 [Node `KeyframeCurve` / Spline Signal & Phối Hợp Procedural Motion]:**
  - Thêm Node `KeyframeCurve` xuất tín hiệu `Scalar` (`f32`) theo thời gian `Tick` (hỗ trợ chế độ theo thời gian tuyệt đối của clip hoặc chuẩn hóa `0% -> 100%` để đóng gói vào `.preset.json`).
  - Cho phép **1 đường Keyframe lái nhiều Node cùng lúc** qua các socket `Mod` (`Pos Mod`, `Scale Mod`, `Rot Mod`, `Opacity Mod`, `Intensity Mod`, `Progress Mod`) và kết hợp tự do với `TimeDriver` / `AudioReactor` (ví dụ envelope vào/ra mượt nhân với nhịp bass).
- [ ] **Task 4.7 [Đồng Bộ Transform Handles, Kho Video Preset Lưu Sẵn & Ẩn `Effect Controls` / `Video Effects` Cũ]:**
  - Nối thao tác kéo thả khung Transform trên Program Monitor (`transform_handles.rs`) trực tiếp vào `Transform2D` Node (hỗ trợ đặt keyframe `Position`/`Scale`/`Rotation` thẳng vào Node Graph).
  - Nâng cấp `CropMask` theo chế độ kép (**Cách 1**: `Edge Crop` 4 cạnh + `Bezier / Pen Mask` nối tool vẽ bút/Ellipse/Polygon trực tiếp trên Program Monitor từ `masks.rs` & `mask.wgsl`, bổ sung chân `Matte Out` để cắm sang `Blend` / `Ultra Keyer`).
  - Đóng gói trọn bộ hiệu ứng Video & Color Grading phổ biến của FilmCraft thành kho **Node Graph Presets (`.preset.json`) lưu sẵn** (Blur, Glow, Vignette, Color Presets, Blur/Distort, Motion Pop-in/out…).
  - Ẩn tab `Effect Controls` và mục `Video Effects` cũ khỏi workspace UI mặc định để chuyển người dùng sang quy trình **Thư viện Node Presets + Node Graph** (vẫn giữ Audio FX & Transition điểm nối cho tới Phase 5).
- [ ] **Task 4.8 [Multi-Branch GPU DAG Texture Pool & Zero-Readback `CustomWgsl`]:**
  - Nâng cấp bộ thực thi từ pipeline tuyến tính 1 luồng (`gpu_plan.rs` / `LayerFx`) lên **DAG Multi-Texture Pool trên GPU** (`crates/gpu` + `crates/render`), giúp các đồ thị rẽ nhánh nhiều luồng song song (vd: `Cinematic Soft Glow`, `Spotlight Invert`, `Keyer` nối `Garbage Matte` động từ `ShapeGenerator`) chạy 100% trên VRAM không rơi về `eval_item_graph` CPU.
  - Chuyển **`CustomWgsl` (`crates/gpu/src/custom_wgsl.rs`) sang Zero-Readback**: giữ kết quả texture trung gian trực tiếp trên GPU VRAM khi nối tiếp với các Node GPU khác thay vì đọc ngược pixel về `Image` CPU.
- **Tiêu chuẩn nghiệm thu (DoD 4):** Phụ đề Karaoke nhảy màu theo giọng nói mượt mà 60fps; `TextGenerator`/`ShapeGenerator` & đồ thị DAG rẽ nhánh nhiều lớp chạy 100% VRAM không readback CPU; đặt được keyframe mượt (Linear/Ease) theo Playhead cho tham số Node lẫn dùng `KeyframeCurve` Node cắm dây điều khiển nhiều Node cùng lúc; kéo khung Transform trên Program Monitor ăn thẳng vào `Transform2D` Node; kho Video Presets lưu sẵn áp 1-click thay thế `Video Effects` & `Effect Controls` cũ.

---

## ⚪ GIAI ĐOẠN 5: AUTOMATION WORKFLOW GRAPH, AI LOCAL, MCP & XÓA SẠCH `Effects` / `Effect Controls` FILMCRAFT (PHASE 5)
**Trạng thái:** ⚪ **CHỜ TRIỂN KHAI**  
**Mục tiêu:** Xây dựng **`Workflow / Automation Graph`** tách biệt (`.workflow.json` 1-click), triển khai `Auto Cut Silence` thuần RMS/dB (không Silero VAD), tích hợp mô hình AI Offline (Whisper sinh phụ đề, Dịch, AI Visual Face Swap / Rembg), mở cổng MCP Server (`rmcp`) và **hoàn tất thay thế nốt Audio FX / Timeline Transition để xóa bỏ hoàn toàn panel `Effects` & `Effect Controls` cũ của FilmCraft**.

- [ ] **Task 5.1 [Auto Cut Silence Thuần RMS/dB (Không Dùng Silero VAD)]:**
  - Tái sử dụng `mono_rms_peak` & `linear_rms_to_db` (không phụ thuộc ONNX / Silero VAD theo Quyết định #45) quét PCM trong `crates/engine`.
  - Lệnh `⚡ Auto Cut Silence`: Tự động dò khoảng im lặng theo `Threshold dB`, `Min Silence`, `Padding`, cắt và xóa dồn sạch sẽ trong 1 bước Undo `Ctrl + Z`, **giữ nguyên Effect Node Graph trên các mảnh clip còn lại**.
- [ ] **Task 5.2 [Local Whisper Transcription]:**
  - Nhận diện giọng nói tiếng Việt/tiếng Anh offline bằng Whisper/Moonshine.
  - Tự động sinh clip Subtitle gắn vào timeline và nối dây vào Node Text Karaoke.
- [ ] **Task 5.3 [AI Visual Inference Node: Face Swap & Background Removal]:**
  - Tích hợp mô hình Computer Vision ONNX qua `ort` tăng tốc GPU (Vulkan / DirectML).
  - Triển khai `AiFaceSwapNode` (hoán đổi khuôn mặt / Swiper) và `AiMatteNode` (tách nền người tự động không cần phông xanh).
  - Nhận luồng Texture GPU từ Node Graph, xử lý per-frame và xuất Texture có kênh Alpha.
- [ ] **Task 5.4 [MCP Server & Antigravity CLI Driver]:**
  - Mở cổng MCP Server nội bộ bằng `rmcp` trong `apps/darkworks-cli`.
  - Phơi bày toàn bộ lệnh `Session::execute` (cắt clip, nối dây shader, áp preset, tua playhead).
  - Cho phép AI Agent tự động dựng video theo yêu cầu qua terminal.
- [ ] **Task 5.5 [Audio DSP Nodes, Edit-Point Transition Bridge & Xóa Sạch `Effects` / `Effect Controls` Cũ]:**
  - Bổ sung Audio DSP Nodes trong Node Graph (Volume, Pan, EQ, Audio Crossfade) hoặc tách gọn điều khiển âm lượng/EQ sang Audio Mixer + Node Graph.
  - Nối cơ chế kéo-thả Preset `Transition` vào điểm nối (Edit Point) giữa 2 clip trên Timeline.
  - Gỡ bỏ hoàn toàn panel `PanelKind::Effects` và `PanelKind::EffectControls` cũ khỏi giao diện Darkworks (`dock.rs`, `panels.rs`, menu `Window`), thay 100% bằng **Thư viện Node Presets + Node Graph Panel**.
- [ ] **Task 5.6 [⚙️ `Workflow / Automation Graph` Tách Biệt & `.workflow.json` 1-Click]:**
  - Kế hoạch chi tiết lưu tại [action-node-automation.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/action-node-automation.md) (Quyết định #47).
  - Tạo tab/canvas `Workflow Graph` tách rời khỏi `Effect Node Graph`, truyền dữ liệu thật (`ClipRef`, `TimeRanges`, `AudioBuffer`, `Transcript`, `FxPreset`, `Trigger`) qua các node *Reader ➔ Processor/AI (`Silence Detector`, `Whisper`, `Translate`) ➔ Writer (Cắt/Thêm/Sửa/Xóa Timeline, dùng chung `TextGenerator`/`CaptionTrack`)*.
  - Đóng gói sẵn các pipeline thành **`.workflow.json`** chạy bằng 1 nút bấm trên Toolbar Timeline.
- **Tiêu chuẩn nghiệm thu (DoD 5):** Bấm `Auto Cut Silence` (RMS/dB) băm sạch khoảng lặng video 10 phút dưới 5 giây và giữ nguyên FX clip; Whisper tạo phụ đề chuẩn 95%; Face Swap và tách nền AI chạy trơn tru; chạy được `.workflow.json` 1-click lẫn tùy biến trong `Workflow Graph`; điều khiển cắt ghép video từ prompt terminal thành công 100%; UI không còn `Effects` / `Effect Controls` cũ.

---

## ⚪ GIAI ĐOẠN 6: EXPORT PIPELINE, TỐI ƯU & PHÁT HÀNH (PHASE 6)
**Trạng thái:** ⚪ **CHỜ TRIỂN KHAI**  
**Mục tiêu:** Xuất video ra file thành phẩm (MP4 H.264 / ProRes) tăng tốc phần cứng GPU, kiểm toán an toàn bộ nhớ và phát hành bản cài đặt Linux (AppImage / Binary).

- [ ] **Task 6.1 [Hardware Export Render Job]:**
  - Luồng xuất file ngầm tận dụng encoder phần cứng Linux (VA-API / NVENC) xuất MP4 H.264 và Apple ProRes 422 HQ từ `crates/export`.
- [ ] **Task 6.2 [Kiểm Toán Bộ Nhớ & Ổn Định]:**
  - Khóa cứng RAM dưới 2GB trong cả quá trình playback lẫn render xuất file.
- [ ] **Task 6.3 [Packaging & GitHub Release]:**
  - Đóng gói ứng dụng thành file thực thi duy nhất kèm desktop launcher và icon.
  - Chạy quy trình `/release-github` phát hành bản `v0.1.0` lên GitHub Release kèm Changelog chuẩn 3 tầng (What's New / Improvements / Fixes).
- **Tiêu chuẩn nghiệm thu (DoD 6):** Xuất video 1080p 60fps mượt mà, phát chuẩn trên VLC/YouTube; binary chạy được trên mọi distro Linux (Ubuntu, Arch, Fedora).

---

## ⚪ GIAI ĐOẠN 7 (POST-MILESTONE / SAU PRODUCTION): MỞ RỘNG HIỆU ỨNG CHUYÊN SÂU (PHASE 7+)
**Trạng thái:** ⚪ **KẾ HOẠCH SAU MILESTONE PRODUCTION**  
**Mục tiêu:** Bổ sung các Atomic Nodes chuyên sâu đòi hỏi toán học/pipeline riêng sau khi hoàn tất Milestone phát hành chính thức (Phase 1–6).

- [ ] **Task 7.1 [Atomic Node `Transform 3D` (Lightworks 3D DVE / Perspective)]:**
  - Tách bạch thành Atomic Node độc lập với `Transform 2D` (dùng phép chiếu phối cảnh Homography 3×3 thay cho Affine 2×3).
  - Tham số đầy đủ: `Pos X/Y/Z` (xa/gần camera), `Rot X (Tilt)`, `Rot Y (Swivel)`, `Rot Z (Roll)`, `Pivot X/Y/Z`, `Perspective (FOV)`, `Hide Backface`, cùng các socket `Mod` điều khiển theo `TimeDriver` / `AudioReactor` / `KeyframeCurve`.
  - Tái sử dụng nền toán học từ `basic_3d` (`crates/render/src/effects.rs`) & `rotate_3d` (`crates/render/src/vfx/distort.rs`), biên dịch sang shader Compute WGSL trong `crates/gpu/src/node_fx.wgsl` để chạy 100% GPU 60fps.
- [ ] **Task 7.2 [Mở Rộng Nhóm Transition Đặc Thù & Optical Flow (Tồn Đọng 2026-11-28)]:**
  - Hiện tại `DarkNode::Transition` áp dụng **Phương án A** (8 kiểu cốt lõi dùng chung động cơ `transitions::apply_scaled` của FilmCraft). Các hiệu ứng không ghép được từ Atomic Nodes 2D hiện có được ghi nhận xử lý sau:
    1. **Chuyển cảnh 3D thật (`Page Peel` uốn trụ + bóng đổ, `3D Spin`, `Cube Spin`, `3D Roll`, `Flip/Fold Motion`):** Kết hợp `Transform 3D` (Task 7.1) hoặc mở chế độ `effect_id` qua `cards.rs` / `motion.rs` của FilmCraft.
    2. **Optical Flow (`Morph Cut`) & Burn FBM:** Tái sử dụng `crate::flow::interpolate` / `burn_alpha` (kết hợp Phase 5 AI/Flow hoặc mở rộng `Transition` nếu cần full 84 hiệu ứng từ `vtransition.rs`).
    3. **Tối ưu GPU cho `Transition`:** Hiện `transitions::apply_scaled` chạy CPU; cân nhắc đưa các chế độ phổ biến sang GPU WGSL nếu phát `4K` bị nghẽn.
- [ ] **Task 7.3 [⬛ Black Node Compound Subgraph Hoàn Chỉnh (`Dynamic ExposedPort`, Drill-down & GPU Flatten)]:**
  - Kế hoạch chi tiết lưu tại [black-node-compound.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/black-node-compound.md).
  - Nâng cấp `DarkNode::BlackNode` với `ExposedPort` động cho từng preset (`0→1`, `1→1`, `2→2`...), chống rối 2 chiều (`Collapse Selection` / `VisualGroup -> Pack to Black Box` / `Import Preset as Black Box`), Drill-down + Breadcrumb, render đệ quy 8 tầng và `flatten_black_nodes` trước `gpu_plan.rs` để giữ 100% GPU 60 FPS.

---

## 📌 BẢNG SO SÁNH NỀN TẢNG FILMCRAFT VÀ ĐỘT PHÁ DARKWORKS

| Thành Phần Hệ Thống | Lớp Nền FilmCraft (Kế Thừa) | Đột Phá Mới Của Darkworks |
| :--- | :--- | :--- |
| **Hạ tầng Media & Giải mã** | Giải mã VA-API Linux, Ring-Buffer < 2GB | Giữ nguyên 100% năng lực giải mã GPU |
| **Đồng bộ Âm thanh A/V** | Audio Clock Master qua `cpal` | Giữ nguyên, mở rộng Socket trích xuất Peak RMS |
| **Hệ thống Quản lý Dự án** | Snapshot Copy-on-Write `Arc<Project>` | Bổ sung định dạng mở `.preset.json` |
| **Giao diện & Cắt ghép** | Docking panels, Timeline kiểu Premiere (`'`, `;`) | **Cấy ghép Lightworks Mark & Park (`I, O, P, X, Z, S` + Dải Cyan)** |
| **Cơ chế Hiệu ứng Video** | Danh sách tuần tự `Vec<EffectInstance>` | **ĐỘT PHÁ: Đồ thị DAG Node Graph (`egui_snarl`)** |
| **Thư viện Shaders** | 93 file Shaders WGSL đơn lẻ | **Chuyển đổi thành 93 Atomic Nodes có dây nối** |
| **Tạo Chữ & Vector 2D** | Cơ bản | **Canvas 2D GPU (Vello): Phụ đề Karaoke nhảy màu** |
| **Trí Tuệ Nhân Tạo & CLI** | Chưa tích hợp | **AI Offline (Silero VAD, Whisper) + MCP Server** |
| **Cơ chế Cập nhật** | Tự động báo popup cập nhật FilmCraft | **Đã xóa bỏ hoàn toàn, chạy độc lập 100%** |
