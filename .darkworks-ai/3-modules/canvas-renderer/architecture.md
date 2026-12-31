# MODULE KIẾN TRÚC: CANVAS 2D RENDERER (canvas-renderer/architecture.md)
@crate: `crates/canvas-renderer` | @layer: L3 / 2D Vector & Text Engine | @status: ✅ IMPLEMENTED (Phase 4.1–4.4, commit `8648234`)

## 1. VAI TRÒ & TRÁCH NHIỆM
Tạo hình 2D (Motion Graphics, Subtitle Karaoke, Lower-third, Biểu đồ, Infographic) làm **Generator Node** trong Node Graph mà không nhúng trình duyệt web — nhẹ hơn Chromium ~100 lần, không nghẽn băng thông đọc pixel về CPU.

## 2. NỀN TẢNG CÔNG NGHỆ (HIỆN TẠI)
- **vello_cpu (Vello CPU rasterizer, v0.2):** raster hóa vector 2D (rect, rounded-rect, ellipse, polygon, stroke, glyph fill) thành khung `PremulRgba8` trên CPU. Không cần `wgpu::Device` ở đường eval CPU — kết quả nạp thẳng vào texture GPU ở tầng composite phía sau.
- **cosmic-text (v0.19):** layout font, ngắt dòng, shaping Unicode tiếng Việt (fontconfig + system fonts).
- **swash (v0.2.11):** trích glyph outline (Bezier) từ font để fill vector — không dùng bitmap atlas, nên chữ sắc nét ở mọi kích thước.
- **Vai trò trong Node Graph:** `DarkNode::Canvas2D { scene }` — **generator thuần** (0 input / 1 texture output).
  - Đầu vào: `CanvasScene` (serde, lưu trong `project.json`).
  - Đầu ra: `Image` premultiplied linear RGBA f32 (đúng định dạng compositor) → nạp vào texture GPU.

## 3. CẤU TRÚC CRATE
- `src/scene.rs` (thực chất ở `darkworks-node-graph-core::canvas`): `CanvasScene { background, shapes, texts }`, `CanvasShape::{Rect, Ellipse, Line, Polygon}`, `CanvasText`, `CanvasTextAlign`. Tọa độ chuẩn hóa 0..1; màu straight RGBA 0..1.
- `src/render.rs`: `render_scene(&CanvasScene, w, h) -> Vec<f32>` — dựng `RenderContext` (vello_cpu), vẽ shape qua `fill_rect`/`fill_path`/`stroke_path`, text qua cosmic-text → swash outline → `BezPath` → `fill_path`; `flush()` + `render()` vào `Pixmap`; chuyển premul sRGB8 → premul linear f32.

## 4. LUỒNG DỮ LIỆU
1. Người dùng thêm `Canvas2D` từ palette (hoặc MCP `nodeGraph.setParam`) → scene serde vào `project.json`.
2. `eval_doc_with_video_input` (filmcraft-render) gặp `DarkNode::Canvas2D` → gọi `filmcraft_canvas::render_scene(scene, w, h)` → `Image { w, h, px }`.
3. GPU plan (`gpu_plan.rs`) không nhận generator → fallback CPU DAG path (như `PenMask`/`ShapeGenerator`).
4. Frame dán xuống timeline như mọi node texture.

## 5. GIỚI HẠN & HƯỚNG MỞ RỘNG
- **Đã ghi nhận (DoD 4 "thuần GPU"):** hiện dùng vello_cpu (CPU rasterizer) vì đường eval là CPU DAG; nâng lên vello GPU (`wgpu`) cần device handle ở tầng render — tối ưu tiếp theo nếu cần 60fps cho scene phức tạp.
- **Karaoke nhảy màu:** text đơn sắc đã hỗ trợ; tô màu theo thời gian (`Vec<TimedWord>`) nối với AI worker (Task 5.3+) hoặc `TimeDriver`/keyframe là hướng mở.
- **Chưa có:** SVG import, Vello Mask Wipe, gradient text.
