//! 临时工具：渲染一次触发 cubecl kernel 编译，通过 cubecl-wgpu 的 trace 日志
//! 导出实际生成的 WGSL 源码（[cubecl-wgpu] compiling WGSL module ...）。
//! 用法：cargo run --bin dump_wgsl 2> wgsl_dump.txt
use log::{LevelFilter, Log, Metadata, Record};

struct SimpleLogger;

impl Log for SimpleLogger {
    fn enabled(&self, _: &Metadata) -> bool {
        true
    }
    fn log(&self, record: &Record) {
        eprintln!("[{}] {}", record.level(), record.args());
    }
    fn flush(&self) {}
}

fn main() {
    log::set_logger(&SimpleLogger).unwrap();
    log::set_max_level(LevelFilter::Trace);
    let json = std::fs::read_to_string("src/demo_scene.json").expect("读取 demo_scene.json 失败");
    match rayon_path_tracer_gpu::gpu_raytracer::render_gpu(&json, 64, 64, 4) {
        Ok(rgba) => println!("render ok, rgba len = {}", rgba.len()),
        Err(e) => println!("render err: {e}"),
    }
}
