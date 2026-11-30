# KẾ HOẠCH ĐỊNH NGHĨA & KIẾN TRÚC: WORKFLOW / AUTOMATION GRAPH (action-node-automation.md)
@project: DARKWORKS | @module: Automation Workflow Graph (Tách biệt khỏi Effect Node Graph) | @status: ⚪ ĐÃ CHUYỂN SANG PHASE 5 (Phase 3 chỉ tập trung Node Effect)
@parent_task: `Task 5.1`, `Task 5.2`, `Task 5.6` (Phase 5) trong [master-plan-a-z.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/master-plan-a-z.md#L154-L185)

> **Quyết định điều chỉnh kiến trúc (2026-11-30):**  
> Loại bỏ cách nhồi ghép `ActionNode` vào chung bảng **Effect Node Graph** (gây phi lý khi vừa xử lý pixel 60 FPS vừa tự động hóa Timeline). Tách thành **hai hệ thống đồ thị rõ ràng**, đồng thời đóng gói sẵn thành **`.workflow.json` chạy 1-click** cho người dùng dựng phim bình thường.

---

## 1. TẠI SAO TÁCH RIÊNG 2 ĐỒ THỊ THÌ MỌI THỨ MỚI HỢP LÝ?

| Tiêu chí | 🎨 Tab 1: Effect Node Graph (Nuke / Fusion) | ⚙️ Tab 2: Workflow / Automation Graph (n8n / ComfyUI) |
| :--- | :--- | :--- |
| **Mục đích** | Xử lý hình ảnh, màu sắc, VFX, Audio-React cho từng Clip / FX Clip. | Tự động hóa quy trình dựng phim **Cắt – Thêm – Sửa – Xóa** hàng loạt trên Timeline. |
| **Tần suất chạy** | **60 FPS** (liên tục mỗi khung hình khi phát / render). | **1 lần** khi bấm `[ ▶ Run Workflow ]` (hoặc chạy 1-click từ nút Toolbar Timeline). |
| **Gắn vào Clip?** | **CÓ** (`TrackItem.node_graph`). | **KHÔNG** — chạy ở cấp Project/Timeline thông qua `Session::execute`, `Ctrl+Z` 1 lần hoàn tác sạch sẽ. |
| **Dữ liệu qua dây** | `Texture` (Lam), `Scalar`/`Vec2` (Vàng), `AudioFloat` (Lục). | `ClipRef` (danh sách clip), `TimeRanges` (các đoạn `[start, end]`), `AudioBuffer`, `Transcript` (phụ đề), `FxPreset`, `Trigger`. |
| **Người dùng cuối** | Kéo dây chỉnh hình/hiệu ứng cho clip. | **Mặc định chỉ bấm 1 nút** (chạy `.workflow.json` dựng sẵn như *"Auto Cut Silence"*, *"Auto Sub + Dịch"*); chỉ mở bảng nối dây khi muốn tự chế quy trình mới! |

### Giải quyết triệt để 2 điểm phi lý cũ:
1. **Không còn chuyện "cắt clip rồi mất/dính `ActionNode`":** `Workflow Graph` đứng ngoài Timeline — khi nó cắt clip làm 20 đoạn, **hiệu ứng hình ảnh (`Effect Node Graph`) sẵn có trên các đoạn giữ lại vẫn còn nguyên**, còn `Workflow` không bao giờ dính vào ruột clip.
2. **Không bắt người dùng phải nối 4–5 node mỗi lần muốn tạo Sub / Cắt khoảng lặng:**
   - **Ở tầng Editor thông thường:** Người dùng chỉ bấm nút **1-click** (*Auto Cut Silence*, *Auto Subtitles...*) trên Timeline/Toolbar.
   - **Bên dưới (hoặc cho Power User / AI Agent):** Các công cụ 1-click đó thực chất là các file **`.workflow.json` có sẵn** trong `Workflow Graph` — người dùng nâng cao có thể mở ra để chèn thêm bước (ví dụ: *Nghe Audio ➔ Whisper ➔ **Dịch Tiếng Việt** ➔ Tạo Sub bằng Preset chữ vàng ➔ Áp Color Preset*).

---

## 2. KIẾN TRÚC NODE TRONG `WORKFLOW / AUTOMATION GRAPH`

Mỗi Node trong `Workflow Graph` làm đúng **1 việc nhỏ và truyền dữ liệu thật qua dây nối** sang Node tiếp theo:

```text
[ 📌 Timeline Source ] ──(ClipRef)──┬──▶ [ 🔇 Silence Detector (RMS/dB) ] ──(TimeRanges)──▶ [ ✂️ Cut / Extract Ranges ]
  (Selected / Track V1)             │                                                                    │ (Done)
                                    ├──▶ [ 🧠 Whisper Transcribe ] ──(Transcript)──▶ [ 🌐 Translate ] ──┴──▶ [ 💬 Add Sub Clips ]
                                    │                                                                              ▲
                                    └──────────────────────────────────(Trigger)──▶ [ 🎨 Apply FX Preset ]       │
                                                                                [ 🔤 Preset TextGenerator / Style ]─┘
```

### Danh mục Node theo 4 vai trò (Phục vụ đủ Cắt – Thêm – Sửa – Xóa)
1. **Nhóm Nguồn & Đọc Dữ Liệu (Readers):**
   - `Timeline Source`: Lấy danh sách Clip (`Selected Clips`, `Track V1`, `Track V2`, `All Tracks`) hoặc vùng `[Mark In, Mark Out]`.
   - `Read Audio PCM`: Trích xuất luồng audio từ danh sách Clip để đưa cho node phân tích.
2. **Nhóm Phân Tích & AI (Processors — chỉ chạy 1 lần lúc bấm Run):**
   - `Silence Detector (RMS/dB)`: Dùng hàm thuần toán học `mono_rms_peak` & `linear_rms_to_db` (`Threshold dB`, `Min Silence`, `Padding`) ➔ xuất **`TimeRanges`** (danh sách đoạn im lặng hoặc đoạn có tiếng nói). *Không cần AI/ONNX.*
   - `Whisper Transcribe` *(Phase 5)*: Nhận `Audio` ➔ xuất **`Transcript`** (các câu + từ + `start_tick` / `end_tick`).
   - `Translate Subtitles` *(Phase 5)*: Nhận **`Transcript`** ➔ dịch sang ngôn ngữ đích ➔ xuất **`Transcript`** mới.
3. **Nhóm Tác Động Timeline (Writers — Cắt / Thêm / Sửa / Xóa qua `Session::execute`):**
   - **CẮT:**
     - `Cut / Extract Ranges`: Nhận `ClipRef` + `TimeRanges` ➔ cắt bỏ khoảng im lặng & kéo dồn Timeline (giữ nguyên Effect sẵn có trên các đoạn còn lại, đồng bộ A/V link).
     - `Split at Playhead / Markers`: Cắt clip tại Playhead hoặc tại danh sách mốc `TimeRanges` (ví dụ cắt theo nhịp beat).
   - **THÊM:**
     - `Add Subtitle Clips`: Nhận **`Transcript`** + chọn **Style mẫu** (dùng `CaptionTrack` hoặc clone một `.preset.json` có `TextGenerator`, không đẻ thêm node Text riêng) ➔ rải loạt clip sub lên Track mới.
     - `Add Overlay FX Clip`: Chèn FX Clip theo `TimeRanges` hoặc `[Mark In, Mark Out]`.
     - `Add Markers`: Cắm marker lên Ruler tại các mốc `TimeRanges`.
   - **SỬA:**
     - `Apply FX Preset`: Áp (hoặc nối) một `.preset.json` của `Effect Node Graph` lên các `ClipRef` đầu vào.
     - `Close Gaps`: Dồn khít các khoảng trống trên Track.
     - `Batch Clip Props`: Chỉnh `Speed`, `Mute`, `Label Color` hàng loạt cho `ClipRef`.
   - **XÓA:**
     - `Extract / Lift Ranges`: Xóa dồn hoặc xóa giữ chỗ.
     - `Clear Clip FX`: Gỡ `Effect Node Graph` khỏi các `ClipRef` (không xóa clip).
4. **Cơ chế Lưu & Chạy 1-Click (`.workflow.json`):**
   - Lưu trọn vẹn đồ thị Workflow thành file `.workflow.json` (tương tự `.preset.json`).
   - Đóng gói sẵn các workflow mẫu (`Auto Cut Silence`, `Podcast Cleanup + Color`, `Auto Sub + Translate VI`) để chạy ngay bằng **1 nút bấm trên Toolbar** mà không cần người dùng mở bảng node.

---

## 3. LỘ TRÌNH THỰC HIỆN Ở PHASE 5 (ĐỂ PHASE 3 TẬP TRUNG 100% NODE EFFECT)

| Đợt (trong Phase 5) | Phạm vi triển khai | Ghi chú kiến trúc |
| :--- | :--- | :--- |
| **Đợt 5A — Lõi Engine Timeline CRUD & `Auto Cut Silence` (RMS/dB)** | 1. Tách sạch ranh giới: không ghi `ActionNode` vào `TrackItem.node_graph` khi áp hiệu ứng clip.<br>2. Xây lệnh nguyên tử `sequence.autoCutSilence` (hoặc `nodeGraph.autoCutSilence`) dùng `mono_rms_peak` / `linear_rms_to_db` (không Silero VAD), giữ nguyên FX clip & A/V sync trong 1 `Undo` `Ctrl+Z`.<br>3. Bổ sung các lệnh Timeline CRUD còn lại (`Close Gaps`, `Batch Props`, `Remove FX in Scope`). | Lõi lệnh Engine (`Session::execute`) này được **tái sử dụng 100%** làm backend cho Writer Nodes của `Workflow Graph` lẫn MCP Server `rmcp`. |
| **Đợt 5B — Tab `⚙️ Workflow Graph` & `.workflow.json` 1-Click** | 1. Tạo `WorkflowDoc` + `WorkflowNode` tách khỏi `DarkNode` của Effect Graph (dùng chung `egui_snarl`).<br>2. Triển khai luồng dữ liệu thật qua dây (`ClipRef`, `TimeRanges`, `AudioBuffer`, `Transcript`, `FxPreset`, `Trigger`) + Runner thực thi topo.<br>3. Đóng gói `.workflow.json` + nút chạy 1-click trên Toolbar Timeline cho Editor thường. | Không làm phình `crates/node-graph-core/src/node.rs` (`589` dòng) hay `crates/engine/src/node_graph.rs` (`661` dòng). |
| **Đợt 5C — Nối AI Offline (`Whisper` / `Translate` / `Add Sub Clips`)** | Gắn `Whisper Transcribe`, `Translate Subtitles` và `Add Subtitle Clips` (dùng chung `TextGenerator` preset / `CaptionTrack`) vào `Workflow Graph`. | Kết hợp thẳng với `crates/ai-workers` & cổng MCP `rmcp`. |

---

## 4. GHI CHÚ KIỂM SOÁT CODE & PHÂN TẦNG
- **Không nhồi vào `crates/engine/src/node_graph.rs` (`661` dòng):** Mọi lệnh Timeline Automation mới phải đặt trong module riêng (`crates/engine/src/node_graph_actions.rs` hoặc `crates/engine/src/workflows.rs`).
- **Tách hàm đo RMS/dB dùng chung (`xtask layers`):** Chuyển `mono_rms_peak` & `linear_rms_to_db` từ `crates/render/src/nodes/signals.rs` xuống crate tầng thấp hơn mà cả `engine` và `render` đều dùng được (nếu `engine` không phụ thuộc `render`).
- **Trình tự kiểm toán bắt buộc khi code:** `cargo check`, `cargo clippy -- -D warnings`, `cargo test`, `cargo xtask layers`, `python3 .agents/harness/audit.py` (`< 700` dòng/file).
