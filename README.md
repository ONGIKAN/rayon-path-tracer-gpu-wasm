# rayon-path-tracer-gpu-wasm

基于 [cubecl](https://github.com/tracel-ai/cubecl) 0.10 / WebGPU 的 **GPU 路径追踪渲染内核**，
是 [rayon-path-tracer-wasm](https://github.com/ONGIKAN/rayon-path-tracer-wasm)（多核 CPU + GPU 双模式
路径追踪渲染器）的 **GPU 后端独立 crate**。

主项目采用「双 wasm 产物」架构：

- **CPU 产物**：rayon 多线程 + `wasm-bindgen-rayon`（需 `atomics` 目标特性）；
- **GPU 产物**（本仓库）：cubecl / WebGPU，刻意**不携带 `atomics` 目标特性**，
  使 wgpu 官方 `fragile-send-sync-non-atomic-wasm` 直接生效，无需 vendor patch。

网页端（主项目 `web/editor.html`）在 GPU 模式下动态 `import` 本仓库编译出的
`pkg_gpu/rayon_path_tracer_gpu.js` + `rayon_path_tracer_gpu_bg.wasm` 完成渲染。

## 在线演示

- [3D 场景编辑器（GPU / CPU 双模式）](https://ONGIKAN.github.io/rayon-path-tracer-wasm/web/editor.html)

## 主项目仓库

- [rayon-path-tracer-wasm](https://github.com/ONGIKAN/rayon-path-tracer-wasm)

## 编译说明

前置要求：`rustup`（含 nightly 工具链）、`wasm-pack`、`wasm32-unknown-unknown` target。
本仓库通过 `rust-toolchain.toml` 固定使用 `nightly-2026-08-31`，并已声明
`wasm32-unknown-unknown` target，切到仓库目录后会自动应用。

```powershell
# 1) 进入仓库目录
cd rayon-path-tracer-gpu-wasm

# 2) 构建 WASM 产物（输出到 pkg/）
wasm-pack build --release --target web

# 3) 复制为仓库内 pkg_gpu/（与主项目 import 路径约定一致）
#    并复制到主项目，供网页端动态加载
Copy-Item -Recurse -Force pkg\* ..\rayon-path-tracer-wasm\pkg_gpu\
```

> 本仓库面向 `wasm32-unknown-unknown` + WebGPU 构建（无需 `cargo-ndk` 等平台 NDK 工具链）。

本地调试（native 渲染，输出 `output_gpu.ppm`）：

```powershell
cargo run --release --bin path_tracer_gpu_cli
```

## 目录结构

```
rayon-path-tracer-gpu-wasm/
├── Cargo.toml            # crate 配置（wgpu 后端 + wasm32 专属依赖）
├── rust-toolchain.toml   # 固定 nightly-2026-08-31 + wasm32 target
├── src/
│   ├── gpu_raytracer.rs  # GPU 路径追踪内核（cubecl kernel，平台无关）
│   ├── lib.rs            # WASM 导出层（gpu_init / render_scene_gpu）
│   ├── main.rs           # 本地调试入口
│   ├── dump_wgsl.rs      # WGSL 导出调试工具
│   └── demo_scene.json   # 内置演示场景
├── pkg/                  # wasm-pack 构建产物（构建后生成）
├── pkg_gpu/              # 供主项目 import 的 GPU WASM 产物
└── vendor/               # 三方依赖 vendor 目录（保留提交）
```
