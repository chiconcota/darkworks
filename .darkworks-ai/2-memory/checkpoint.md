# SỔ BÀN GIAO TIẾN ĐỘ CA KÍP: DARKWORKS (checkpoint.md)
@project: DARKWORKS | @phòng_ban: Node Graph & Audio Reactivity | @status: 🟢 Nâng Cấp `AudioReactor` Beat-Sync Pro (Threshold/Offset/Causal Decay/Shake Out)
@session_end: 2026-11-29 | @next_session_focus: Test thực tế `BlackNode` / Group Node (và kiểm thử `AudioReactor` mới trên GUI) trước khi chuyển sang `Task 3.9` hoặc `ActionNode -> Auto Cut Silence` thuần RMS/dB

> Sổ ghi chép bàn giao công việc giữa các phiên làm việc của AI.  
> Khi mở phiên mới (`/start_session`), nhân viên đọc file này để nắm tiến độ dở dang trong 3 giây.

---

## 1. THÔNG TIN NHÁNH GIT & TRẠNG THÁI HIỆN TẠI
- **Nhánh Git:** `main` (`main...origin/main`, đang có 7 file `.rs` nâng cấp `AudioReactor` + 4 file docs kết ca chưa commit — chờ ý kiến Người Dùng để commit/push).
- **Môi trường:** Linux x86_64, Vulkan (`AMD Radeon Graphics RADV RENOIR`) / VA-API, Pure Rust (`wgpu` + `egui` + `egui_snarl`).
- **Kết quả kiểm toán cuối phiên (PASS 100%):**
  - `cargo check --workspace --all-targets`: **PASS** (`1m 16s`, 0 errors).
  - `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`37.53s`, 0 warnings, 0 errors).
  - `cargo test -p darkworks-node-graph-core -p darkworks-node-graph -p filmcraft-render`: **PASS** (`darkworks-node-graph-core`: 8/8, `darkworks-node-graph`: 16/16, `filmcraft-render`: 298 passed, 3 ignored sẵn có).
  - `cargo xtask layers`: **PASS** (`layers: ok`).
  - `python3 .agents/harness/audit.py`: **0 vi phạm `>= 700` dòng, 0 cảnh báo `> 650` dòng** (`924` files: `23` đạt chuẩn, `901` ngoại lệ Upstream/Vendor).

---

## 2. DANH SÁCH FILE THAY ĐỔI TRONG CA 2026-11-29 (CA 2)

### Nâng Cấp `AudioReactor` & Nền Tảng RMS/dB (`.rs`)
- [node.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/node.rs) (`589` dòng): Thêm `threshold`, `offset`, `decay`, `shake` (`#[serde(default)]`) và pin `2` (`Shake Out: Scalar`) vào `DarkNode::AudioReactor` + test backward-compat JSON.
- [evaluator.rs](file:///mnt/Data/darkworks/crates/node-graph-core/src/evaluator.rs) (`489` dòng): Thêm `pin_scalar_outputs`, `gate_audio_level`, `shake_osc` (dao động lắc âm/dương xác định theo `timeline_time_sec`) + unit test `audio_reactor_threshold_offset_and_bipolar_shake`.
- [viewer.rs](file:///mnt/Data/darkworks/crates/node-graph/src/viewer.rs) (`599` dòng) & [node_controls.rs](file:///mnt/Data/darkworks/crates/node-graph/src/node_controls.rs) (`579` dòng): Bổ sung pin output thứ 3 `Shake Out` và UI `Offset`, `Thresh`, `Decay`, `Shake (± Oscillate)`.
- [signals.rs](file:///mnt/Data/darkworks/crates/render/src/nodes/signals.rs) (`524` dòng) & [nodes.rs](file:///mnt/Data/darkworks/crates/render/src/nodes.rs) (`29` dòng): Đổi `compute_audio_rms_map` sang envelope nhân quả (`Smooth` = Attack, `Decay` = Release tail), cập nhật `lookup_scalar` đọc theo `(src_id, out_pin)`, và export `mono_rms_peak` + `linear_rms_to_db` dùng chung cho `Auto Cut Silence` tương lai.
- [node_graph_tests.rs](file:///mnt/Data/darkworks/crates/render/src/node_graph_tests.rs) (`481` dòng): Bổ sung test `audio_reactor_causal_decay_and_threshold_gate_work_on_transient_kick` kiểm chứng causal envelope + helper `mono_rms_peak`/`linear_rms_to_db`.

### Tài Liệu Kết Ca (`.darkworks-ai/`)
- [architecture.md](file:///mnt/Data/darkworks/.darkworks-ai/3-modules/node-graph/architecture.md), [decision-log.md](file:///mnt/Data/darkworks/.darkworks-ai/2-memory/decision-log.md) (#45), [system_map.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/system_map.md), và [checkpoint.md](file:///mnt/Data/darkworks/.darkworks-ai/2-memory/checkpoint.md).

---

## 3. VẤN ĐỀ ĐÃ GIẢI QUYẾT TRONG PHIÊN
1. **Giải đáp & xử lý triệt để UX nối nhiều `Blur / Sharpen` và 3 điểm nghẽn "CapCut giật giật" trên `AudioReactor`:**
   - Giải thích rõ `Reroute` chỉ nhận 1 dây vào (muốn chạy 2 `Blur / Sharpen` cùng lúc phải nối nối tiếp hoặc trộn qua `Blend`, còn 1 `AudioReactor` chia dây vào nhiều `Radius Mod` bình thường).
   - Khắc phục hiện tượng `Scale Mod` co rúm về `0.01x` lúc im lặng nhờ `Offset = 1.0`, lọc tiếng nền nhỏ bằng `Threshold`, loại bỏ phồng trước nhịp trống bằng envelope nhân quả (`Smooth`/`Decay`), và hỗ trợ rung lắc 4 hướng/xoay 2 chiều qua `Shake (± Oscillate)` + chân `Shake Out` (pin `2`).
2. **Chốt kiến trúc `Auto Cut Silence` thuần toán học:**
   - Giám Đốc chốt **không dùng Silero VAD / AI** cho `Auto Cut Silence`; tái sử dụng hàm đo RMS/dB thuần (`mono_rms_peak` / `linear_rms_to_db`) để quét clip và gọi lệnh cắt Timeline từ `ActionNode`.

---

## 4. KẾ HOẠCH BÀN GIAO CA KẾ TIẾP (NEXT ACTIONS CHECKLIST)
- [ ] **1. Test thực tế `BlackNode` & Visual Group Node trên GUI (ưu tiên đầu ca sau của Người Dùng):**
  - Kiểm tra đóng gói/drill-down `BlackNode` (`Exposed Pins`), gom/rã nhóm `VisualGroup`, lưu/nạp `.preset.json`, và xác nhận `AudioReactor` mới trên GUI (combo 1 node lái `Scale Mod` + `Pos Mod` + `Rot Mod`).
- [ ] **2. Test nốt các Atomic Nodes còn lại & quyết định bước tiếp theo:**
  - Hoàn tất kiểm tra `ColorGrade`, `DistortLens`, `TextGenerator`, `ShapeGenerator`, `Transition`, `CustomWgsl`.
  - Theo yêu cầu Người Dùng sau khi test xong: hoặc triển khai **`ActionNode -> Auto Cut Silence` thuần RMS/dB** (`Threshold dB`, `Min Silence`, `Padding`), hoặc chuyển sang **`Task 3.9` (Node & Preset Library Browser)** và đồng bộ bỏ `Silero VAD` khỏi [master-plan-a-z.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/master-plan-a-z.md) nếu cần.
