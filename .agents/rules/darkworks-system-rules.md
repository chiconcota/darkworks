---
trigger: always_on
---
# DARKWORKS SYSTEM RULES (darkworks-system-rules.md)
@target: Darkworks NLE | @engine: Rust + wgpu + egui + vello

> **Tham chiếu gốc:** 6 Khẩu quyết tối thượng, luật Never Crash, trần **700 dòng/file** (`python3 .agents/harness/audit.py`) và SemVer tuân theo [AGENTS.md](file:///mnt/Data/darkworks/AGENTS.md). Không lặp lại ở đây.

## 1. Quy Trình Phát Triển (AI Workflow Protocol)
1. **Context:** Đọc `.darkworks-ai/2-memory/checkpoint.md` & `1-overview/system_map.md` để nắm trạng thái hiện tại.
2. **Isolate Memory:** Chỉ đọc `.darkworks-ai/3-modules/[tên-crate]/` liên quan, tránh tràn ngữ cảnh.
3. **Schema First:** Thiết kế struct, trait & public API trước khi viết thân hàm; giữ L0 (`node-graph-core`, `project`) tách khỏi UI (`egui`) và kiểm tra bằng `cargo xtask layers`.
4. **Documentation Loop:** Cập nhật `3-modules/` + `decision-log.md` khi có thay đổi kiến trúc.

## 2. Ranh Giới Cargo Workspace Thực Tế (L0 ➔ L6)
- **L0 Dữ liệu & Đồ thị thuần:** `crates/node-graph-core` (`NodeGraphDoc`, `DarkNode`, `DagEvaluator`, `WgslParser`), `crates/project`, `crates/time` (`Tick` nguyên thủy, cấm `f64`).
- **L1–L3 Media, GPU & Render:** `crates/media` (VA-API, LRU cache, `cpal`), `crates/gpu` (`wgpu`, `node_fx.wgsl`, `custom_wgsl`), `crates/render` (`node_graph`, `nodes/`). *(Vello Canvas 2D, MCP/Automation, AI Workers sẽ gắn theo lộ trình Phase 4–5).*
- **L4 Engine & L5 UI:** `crates/engine` (`Session::execute` + lệnh `nodeGraph.*`), `crates/node-graph` (`egui_snarl` UI/controls), `crates/ui-egui` (4 panels, Timeline, Monitor, `node_graph_bridge`), `apps/darkworks` & `apps/darkworks-cli`.
