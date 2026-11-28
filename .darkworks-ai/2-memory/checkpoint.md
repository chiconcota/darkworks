# SỔ BÀN GIAO TIẾN ĐỘ CA KÍP: DARKWORKS (checkpoint.md)
@project: DARKWORKS | @phòng_ban: Toàn xưởng | @status: 🟢 Tối Ưu Bộ Luật Buồng Lái AI (`always_on` -61.4%, `scope-*.md` theo `glob`)
@session_end: 2026-11-29 | @next_session_focus: Test thực tế `Transition` (`TimeDriver::Clip01` & `Duration`) + các Atomic Nodes còn lại trước khi chuyển sang `Task 3.9` (Node & Preset Library Browser)

> Sổ ghi chép bàn giao công việc giữa các phiên làm việc của AI.  
> Khi mở phiên mới (`/start_session`), nhân viên đọc file này để nắm tiến độ dở dang trong 3 giây.

---

## 1. THÔNG TIN NHÁNH GIT & TRẠNG THÁI HIỆN TẠI
- **Nhánh Git:** `main` (`main...origin/main`, có các thay đổi cấu hình AI rules/skills/docs của phiên `2026-11-29` chưa commit — chờ ý kiến Người Dùng để commit/push).
- **Môi trường:** Linux x86_64, Vulkan (`AMD Radeon Graphics RADV RENOIR`) / VA-API, Pure Rust (`wgpu` + `egui` + `egui_snarl`).
- **Kết quả kiểm toán cuối phiên (PASS 100%, không sửa code `.rs` trong phiên này):**
  - `cargo check --workspace --all-targets`: **PASS** (`51.21s`, 0 errors).
  - `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`28.61s`, 0 warnings, 0 errors).
  - `cargo xtask layers`: **PASS** (`layers: ok`).
  - `python3 .agents/harness/audit.py`: **0 vi phạm `>= 700` dòng, 0 cảnh báo `> 650` dòng** (`924` files: `23` đạt chuẩn, `901` ngoại lệ Upstream/Vendor).

---

## 2. DANH SÁCH FILE THAY ĐỔI TRONG CA 2026-11-29 (KÈM LIÊN KẾT MARKDOWN)

### Tối Ưu Rules & Scoped Guardrails (`.agents/rules/`, `AGENTS.md`)
- [AGENTS.md](file:///mnt/Data/darkworks/AGENTS.md) (`109` dòng, `8,545` bytes): Đồng bộ `/start_session` & `/end_session` với cơ chế rule mới; **xóa `.agents/AGENTS.md`** (trùng 100%).
- [improve.md](file:///mnt/Data/darkworks/.agents/rules/improve.md) (`9` dòng, `1,156` bytes): Nén còn guardrail toàn cục cốt lõi + nguyên tắc "Vào kỹ – Ra định kỳ".
- [darkworks-system-rules.md](file:///mnt/Data/darkworks/.agents/rules/darkworks-system-rules.md) (`18` dòng, `1,764` bytes): Bỏ trùng lặp với `AGENTS.md`, giữ AI Workflow Protocol 4 bước & Cargo Workspace map L0➔L6.
- [docs-management.md](file:///mnt/Data/darkworks/.agents/rules/docs-management.md) (`43` dòng, `3,099` bytes): Chuyển từ `always_on` sang `trigger: model_decision`.
- [scope-render-gpu.md](file:///mnt/Data/darkworks/.agents/rules/scope-render-gpu.md) (`10` dòng, `1,306` bytes): Mới — `trigger: glob` (`**/crates/render/**, **/crates/gpu/**`).
- [scope-node-graph-ui.md](file:///mnt/Data/darkworks/.agents/rules/scope-node-graph-ui.md) (`10` dòng, `1,086` bytes): Mới — `trigger: glob` (`**/crates/node-graph/**, **/crates/ui-egui/**, **/vendor/egui-snarl/**`).

### Workflows, Skills & Bộ Nhớ (`.agents/`, `.darkworks-ai/`)
- [start_session/SKILL.md](file:///mnt/Data/darkworks/.agents/skills/start_session/SKILL.md) & [workflows/start_session.md](file:///mnt/Data/darkworks/.agents/workflows/start_session.md): Bỏ bước đọc lặp `improve.md`.
- [end_session/SKILL.md](file:///mnt/Data/darkworks/.agents/skills/end_session/SKILL.md) & [workflows/end_session.md](file:///mnt/Data/darkworks/.agents/workflows/end_session.md): Phân loại rõ ghi lỗi cục bộ vào `checkpoint.md`, bẫy lặp lại vào `scope-*.md` / `improve.md`, và rà tỉa định kỳ.
- [system_map.md](file:///mnt/Data/darkworks/.darkworks-ai/1-overview/system_map.md) & [decision-log.md](file:///mnt/Data/darkworks/.darkworks-ai/2-memory/decision-log.md) (#44): Cập nhật cây thư mục và ghi nhận quyết định tối ưu; **xóa `.darkworks-ai/2-memory/self-improve.md`**.

---

## 3. VẤN ĐỀ ĐÃ GIẢI QUYẾT TRONG PHIÊN
1. **Giảm ~61.4% payload `always_on` mỗi lượt chat:** Từ `41,175` bytes (`6` file) xuống **`15,898` bytes** (`4` file: `AGENTS.md`, `rust-architect.md`, `darkworks-system-rules.md`, `improve.md`).
2. **Loại bỏ "nghĩa địa log" & nạp rule đúng ngữ cảnh:** Xóa `self-improve.md` bị bỏ quên, chuyển bẫy đặc thù theo crate sang `scope-*.md` (`trigger: glob`) và chuyển `docs-management.md` sang `model_decision`.

---

## 4. KẾ HOẠCH BÀN GIAO CA KẾ TIẾP (NEXT ACTIONS CHECKLIST)
- [ ] **1. Nghiệm thu thực tế `Transition` + `TimeDriver` mới trên GUI:**
  - Chạy lại kịch bản: (a) `TimeDriver` `Clip 0→1` với `Markzone` hoặc 2 clip gối đầu (`V1` + `V2`), (b) `TimeDriver` `Duration = 2.0s`, (c) 1 clip nối `Input A` chuyển sang đen.
- [ ] **2. Test thực tế các Atomic Nodes còn lại:**
  - `ColorGrade`, `BlurSharpen` (6 kiểu), `DistortLens` (13 kiểu), `AudioReactor`, `TextGenerator`, `ShapeGenerator`, `Reroute`, `CustomWgsl` và đồ thị đa nhánh.
  - Chưa chuyển sang `Task 3.9` (Node & Preset Library Browser) cho tới khi Người Dùng xác nhận test xong toàn bộ các Node.
