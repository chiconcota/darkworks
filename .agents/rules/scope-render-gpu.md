---
trigger: glob
globs: **/crates/render/**, **/crates/gpu/**
---
# SCOPED GUARDRAILS: RENDER & GPU (`crates/render`, `crates/gpu`)

- **Chống rớt Timeline về CPU (`layered_at` fallback):** Thêm `FxOp` GPU chưa đủ; luôn kiểm chứng bằng unit test xem `plan_frame` có trả về `FramePlan::Layers` (kể cả `VideoInput("V2")`, `Blend(V1)` khi `V1` trống, `Blend` nối 1 dây, `AdjustmentLayer`, `|Scale| < 0.5` qua `NodeFxOp::ResampleArea`).
- **Biên khung hình trong WGSL (`ChromaKey` / Neighbor Sampling):** Không trả `[0.0; 4]` cho tọa độ ngoài biên (gây sụt alpha chủ thể sát mép). Luôn `clamp` tọa độ trong `[0..w-1, 0..h-1]` và chỉ choke pixel chuyển tiếp (`0.0 < a < 0.98`).
- **Tái sử dụng động cơ FilmCraft thay vì viết rút gọn:** Với hiệu ứng có sẵn (như `Transition` dùng `vtransition::find_transition` + `transitions::apply_scaled`), bọc gọi lại engine gốc để có sẵn easing, anti-aliasing, motion blur; tránh tự viết công thức thô gây lộ viền.
- **Tách helper theo miền (`gpu_plan.rs` < 700 dòng):** File điều phối chỉ duyệt đồ thị và gọi helper theo miền (`color.rs`, `blur_distort.rs`, `transform_blend.rs`), không nhồi logic mọi Node vào một file.
