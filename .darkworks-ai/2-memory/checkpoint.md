# SỔ BÀN GIAO TIẾN ĐỘ CA KÍP: DARKWORKS (checkpoint.md)
@project: DARKWORKS | @phòng_ban: Node Graph & Kiến Trúc Quy Hoạch | @status: 🟢 Chốt Lộ Trình `BlackNode` (Phase 7) & `Workflow Graph` (Phase 5) — Sẵn Sàng `Task 3.9`
@session_end: 2026-11-30 | @next_session_focus: Triển khai `Task 3.9` — Node & Preset Library Browser (chuyển đổi Effect / `lumetri_presets` từ FilmCraft sang kho `.preset.json` chuẩn `DarkNode`)

> Sổ ghi chép bàn giao công việc giữa các phiên làm việc của AI.  
> Khi mở phiên mới (`/start_session`), nhân viên đọc file này để nắm tiến độ dở dang trong 3 giây.

---

## 1. THÔNG TIN NHÁNH GIT & TRẠNG THÁI HIỆN TẠI
- **Nhánh Git:** `main` (`99f26f3`, trùng `origin/main`, hiện có 6 file tài liệu trong `.darkworks-ai/` vừa cập nhật/tạo mới — chờ ý kiến Người Dùng để commit/push; mã nguồn `.rs` không thay đổi).
- **Môi trường:** Linux x86_64, Vulkan (`AMD Radeon Graphics RADV RENOIR`) / VA-API, Pure Rust (`wgpu` + `egui` + `egui_snarl`).
- **Kết quả kiểm toán cuối phiên (2026-11-30 — PASS 100%):**
  - `cargo check --workspace --all-targets`: **PASS** (`10.55s`, 0 errors).
  - `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`3.88s`, 0 warnings, 0 errors).
  - `cargo xtask layers`: **PASS** (`layers: ok`).
  - `python3 .agents/harness/audit.py`: **0 vi phạm `>= 700` dòng, 0 cảnh báo `> 650` dòng** (`924` files: `23` đạt chuẩn, `901` ngoại lệ Upstream/Vendor).

---

## 2. DANH SÁCH FILE THAY ĐỔI TRONG CA 2026-11-30

### Hồ Sơ Project Managers & Bộ Nhớ (`.darkworks-ai/`)
- [black-node-compound.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/black-node-compound.md) *(mới)*: Tài liệu kiến trúc & kế hoạch kiểm thử đầy đủ cho `BlackNode` (`Dynamic ExposedPort`, chống rối 2 chiều Collapse/Import, Drill-down + Breadcrumb, Render đệ quy & GPU Flatten), đặt trạng thái **Phase 7 (`Task 7.3` — Sau Production)**.
- [action-node-automation.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/action-node-automation.md) *(mới)*: Tài liệu định nghĩa & kiến trúc tách **`Workflow / Automation Graph`** khỏi `Effect Node Graph` (`.workflow.json` 1-click, Timeline CRUD Cắt/Thêm/Sửa/Xóa, `Auto Cut Silence` RMS/dB, Auto-Sub nối Whisper + `TextGenerator`), đặt kế hoạch triển khai ở **Phase 5 (`Task 5.1`, `Task 5.2`, `Task 5.6`)**.
- [master-plan-a-z.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/master-plan-a-z.md): Đánh dấu `Task 3.4` (`BlackNode` ➔ `Task 7.3`) & `Task 3.5` (hoàn thành phần lõi `DagEvaluator` + `ActionNode` `ApplyScope` cơ bản); cập nhật Phase 5 (`Task 5.1` thuần RMS/dB bỏ Silero VAD + thêm `Task 5.6` `Workflow Graph`) và Phase 7 (`Task 7.3`).
- [decision-log.md](file:///mnt/Data/darkworks/.darkworks-ai/2-memory/decision-log.md): Bổ sung **Quyết định #46** (dời `BlackNode` sang Phase 7 `Task 7.3`) và **Quyết định #47** (tách `ActionNode` sang `Workflow / Automation Graph` ở Phase 5).
- [system_map.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/system_map.md) & [architecture.md](file:///mnt/Data/darkworks/.darkworks-ai/3-modules/node-graph/architecture.md): Đồng bộ trạng thái `Task 3.9`, Phase 5 (`Workflow Graph` + `Auto Cut Silence` RMS/dB), Phase 7 (`BlackNode`), và Recent Logs.
- [checkpoint.md](file:///mnt/Data/darkworks/.darkworks-ai/2-memory/checkpoint.md): Biên bản bàn giao ca trực này.

---

## 3. VẤN ĐỀ & QUYẾT ĐỊNH ĐÃ GIẢI QUYẾT TRONG PHIÊN
1. **Kiểm toán hiện trạng thật của `BlackNode` & chốt dời sang Phase 7 (`Task 7.3`):**
   - Phát hiện `DarkNode::BlackNode` hiện mới là khung stub (chưa có `ExposedPort` Input/Output động theo từng preset, chưa có Collapse/Unpack, Drill-down, và `render` trả `None`).
   - Do Phase 3 đã có `VisualGroup` + `.preset.json` (`Task 3.8`), Giám Đốc chốt dời `BlackNode` hoàn chỉnh sang **Phase 7 (`Task 7.3` — Sau Production)** để tập trung hoàn thiện Phase 3.
2. **Phản biện & chốt kiến trúc tách `Workflow / Automation Graph` sang Phase 5 (`Task 5.6`):**
   - Xác định việc nhồi cả xử lý pixel 60 FPS lẫn thao tác Timeline (Cắt/Thêm/Sửa/Xóa, *Auto Cut Silence*, *Auto Sub + Dịch*) vào cùng `Effect Node Graph` là gượng ép.
   - Chốt tách thành **2 đồ thị riêng**: `Effect Node Graph` (chỉ VFX/hình ảnh 60 FPS) và `Workflow / Automation Graph` (chạy 1 lần ở cấp Timeline qua `Session::execute`, đóng gói `.workflow.json` chạy 1-click trên Toolbar), dời toàn bộ sang **Phase 5** để Phase 3 tập trung 100% **Node Effect & Thư viện Preset**.

---

## 4. KẾ HOẠCH BÀN GIAO CA KẾ TIẾP (NEXT ACTIONS CHECKLIST)
- [ ] **1. Trọng tâm chính ca sau — `Task 3.9`: Thư viện Preset & Chuyển Effect từ FilmCraft sang `DarkNode` (`.preset.json`):**
  - Xây dựng **Node & Preset Library Browser** (Search real-time, Category filter, Favorites, Thumbnail preview thống nhất tận dụng `lumetri_presets::preview_image` chạy qua Node Graph, Quick Search `Tab` trên Canvas, kéo-thả áp thẳng vào Node Graph / Clip Timeline).
  - Chuyển đổi các **`lumetri_presets`** và hiệu ứng phổ biến của FilmCraft sang kho **Micro-Presets / `ColorGrade` / FX Presets `.preset.json`** chuẩn `DarkNode` (Quyết định #39 & [master-plan-a-z.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/project-managers/master-plan-a-z.md#L115-L117)).
- [ ] **2. Test nhanh bổ sung (nếu cần trước/sau `Task 3.9`):**
  - Kiểm tra GUI thực tế cho `VisualGroup`, `AudioReactor` mới (`Offset`/`Threshold`/`Decay`/`Shake Out`) và các Atomic Nodes còn lại (`ColorGrade`, `DistortLens`, `TextGenerator`, `ShapeGenerator`, `Transition`, `CustomWgsl`).
