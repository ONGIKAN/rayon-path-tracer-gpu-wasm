//! cubecl GPU（WebGPU/wgpu）路径追踪渲染器 —— 独立 WASM 产物。
//!
//! 双 wasm 产物架构的 GPU 侧：
//! - 本 crate 不含 wasm-bindgen-rayon（无 atomics 目标特性），
//!   因此 wgpu 官方 fragile-send-sync 在 wasm32 下直接生效，无需 vendor patch。
//! - native：`cargo run --release -- <scene.json> [w] [h] [samples]` 渲染到 output_gpu.ppm
//! - WASM：`wasm-pack build --target web --release` 后由 web/editor.html 经
//!   `../pkg_gpu/rayon_path_tracer_gpu.js` 动态 import 调用

pub mod gpu_raytracer;

// ================= WASM 导出层（仅 wasm32 目标编译） =================
//
// ABI 约定：
// - gpu_init() -> Promise<void>：初始化 cubecl WebGPU 后端（navigator.gpu）
// - render_scene_gpu(sceneJson, width, height, samples) -> Promise<Uint8Array>
//   ：GPU 整幅渲染，返回 RGBA 像素缓冲（宽度×高度×4）

#[cfg(target_arch = "wasm32")]
mod wasm_api {
    use super::gpu_raytracer;
    use wasm_bindgen::prelude::*;

    /// 初始化 cubecl WebGPU 渲染后端。
    /// 必须在任何 GPU 渲染调用之前执行一次；浏览器不支持 WebGPU 时返回错误。
    #[wasm_bindgen]
    pub async fn gpu_init() -> Result<(), JsValue> {
        gpu_raytracer::init_wasm()
            .await
            .map_err(|e| JsValue::from_str(&e))
    }

    /// GPU 整幅渲染（cubecl / WebGPU）：返回 RGBA 像素缓冲（width * height * 4 字节）。
    /// 依赖 gpu_init() 已成功初始化；WebGPU 不可用或渲染失败时返回错误。
    #[wasm_bindgen]
    pub async fn render_scene_gpu(
        scene_json: &str,
        width: u32,
        height: u32,
        samples: u32,
    ) -> Result<Vec<u8>, JsValue> {
        gpu_raytracer::render_gpu(scene_json, width, height, samples)
            .await
            .map_err(|e| JsValue::from_str(&e))
    }
}
