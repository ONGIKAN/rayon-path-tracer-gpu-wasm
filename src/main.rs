//! 本地调试入口（native 侧 GPU 渲染验证，无浏览器环境）：
//! - `cargo run --release -- <scene.json> [width] [height] [samples]`
//!   ：cubecl GPU（native wgpu）渲染到 output_gpu.ppm
//! 用于验证 GPU 核心可渲染非黑画面；Web 渲染请走 WASM 导出。
use rayon_path_tracer_gpu::gpu_raytracer;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let (json, w, h, n) = if let Some(path) = args.first() {
        let json = std::fs::read_to_string(path).expect("读取场景 JSON 失败");
        let w = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(640u32);
        let h = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(360u32);
        let n = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(32u32);
        (json, w, h, n)
    } else {
        let json = std::fs::read_to_string("src/demo_scene.json").expect("读取 demo_scene.json 失败");
        (json, 640u32, 360u32, 32u32)
    };

    println!("[GPU] 初始化 cubecl/wgpu 并渲染 {}x{}，每像素 {} 采样...", w, h, n);
    match gpu_raytracer::render_gpu(&json, w, h, n) {
        Ok(rgba) => {
            write_ppm("output_gpu.ppm", w, h, &rgba).expect("写入 output_gpu.ppm 失败");
            println!("完成：output_gpu.ppm");
        }
        Err(e) => {
            eprintln!("GPU 渲染失败: {e}");
            std::process::exit(1);
        }
    }
}

fn write_ppm(path: &str, w: u32, h: u32, rgba: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut f = std::fs::File::create(path)?;
    write!(f, "P3\n{} {}\n255\n", w, h)?;
    for px in rgba.chunks_exact(4) {
        write!(f, "{} {} {}\n", px[0], px[1], px[2])?;
    }
    Ok(())
}
