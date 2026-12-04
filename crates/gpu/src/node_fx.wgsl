// Main entrypoint Compute Shader cho Darkworks Node Graph (`NodeFxOp`).
// Toàn bộ module nhóm nằm trong `src/node_fx/*.wgsl` (`common.wgsl` + từng file nhóm có `fn eval_node_<nhom>_op`)
// và được `crates/gpu/build.rs` tự động quét + sinh hàm `dispatch_node_fx_groups` lúc biên dịch.

@compute @workgroup_size(16, 16)
fn node_fx_px(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= u.i0.y || id.y >= u.i0.z {
        return;
    }
    let p = vec2<i32>(id.xy);
    let pc = vec2<f32>(p) + 0.5;
    let out = dispatch_node_fx_groups(u.i0.x, p, pc);
    textureStore(dst, p, out);
}
