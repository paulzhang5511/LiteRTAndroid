# litert-android

LiteRT（原 TensorFlow Lite）运行时的安全 Rust 绑定，面向 Android（arm64-v8a / x86_64）。

> **注意**：本 crate 不随包分发 LiteRT 原生库（crates.io 限制 .crate 文件 10MB）。
> 需自行获取 LiteRT SDK 的 `.so` 并通过 `LITERT_LIB_DIR` 环境变量指定位置，
> 见下文「获取 LiteRT 运行时库」。

## 特性

- **安全 API**：模型加载、签名解析、CPU / GPU / NPU 加速器编译、张量缓冲读写与推理执行，
  全程安全 Rust 封装，无需手写 FFI。
- **GPU 精度可控**：通过 `Options::set_gpu_precision` 显式指定 GPU 计算精度
  （FP16 / FP32 / FP16+Fp32 累加），避免默认 FP16 导致的数值精度问题。
- **零拷贝缓冲区访问**：`TensorBuffer::lock_read` / `lock_write` 返回 RAII 锁守卫，
  以 `&[u8]` / `&mut [u8]` 视图直接访问底层内存，杜绝悬垂指针与并发访问。
- **异步推理与事件同步**：`CompiledModel::run_async` 配合 `Event`（sync fence fd）实现
  GPU / NPU 的 fence 同步。
- **指标与分析**：委托指标（各加速器接管节点统计）、推理耗时、性能分析器（Profiler）。
- **Android 专用**：非 Android 目标在构建期直接报错，定位清晰。

## 环境要求

- Rust 1.100.1+
- Android NDK（推荐 30.0.16248370），链接器配置参考 cargo-ndk
- 目标三元组：`aarch64-linux-android`（arm64-v8a）、`x86_64-linux-android`（x86_64）

## 快速上手

```toml
[dependencies]
litert-android = "0.1"
```

### CPU 推理

```rust,no_run
use litert_android::accelerator::Hardware;
use litert_android::compiled_model::CompiledModel;
use litert_android::environment::Environment;
use litert_android::options::Options;
use litert_android::types::{Model, SignatureIndex};

# fn main() -> litert_android::Result<()> {
// 1. 创建运行时环境（进程内一个即可，须比所有模型/编译模型活得久）
let env = Environment::build_default()?;

// 2. 从文件加载模型（也支持 from_bytes / from_fd）
let mut model = Model::from_file(&env, std::path::Path::new("/data/local/tmp/model.tflite"))?;

// 3. 编译：指定 CPU 加速器
let options = Options::create_with_accelerator(Hardware::CPU)?;
let compiled = CompiledModel::create(&env, &mut model, &options)?;

// 4. 创建输入/输出缓冲区（尺寸自动取自缓冲区要求）
let sig = SignatureIndex::DEFAULT;
let input_tensor = model.subgraph(model.main_subgraph_index()?)?.input(0)?;
let output_tensor = model.subgraph(model.main_subgraph_index()?)?.output(0)?;
let buffer_type = litert_android::tensor_buffer::TensorBufferType::HostMemory;
let input = compiled.create_input_buffer(&env, sig.0, 0, &input_tensor, buffer_type)?;
let output = compiled.create_output_buffer(&env, sig.0, 0, &output_tensor, buffer_type)?;

// 5. 写入数据并执行推理
let input_bytes = vec![0u8; input.packed_size()?];
input.write(&input_bytes)?;
compiled.run(sig.0, &[input], &[output])?;
let result = output.lock_read()?.to_vec();
# Ok(()) }
```

### GPU 推理（显式 FP32 精度）

GPU 后端默认使用 FP16 计算，对分割等对数值敏感的模型可能产生明显精度损失。
**建议显式设置精度**：

```rust,no_run
use litert_android::accelerator::Hardware;
use litert_android::options::{GpuPrecision, Options};

# fn main() -> litert_android::Result<()> {
let mut options = Options::create_with_accelerator(Hardware::GPU)?;
// 显式指定 FP32 精度；枚举值与 LiteRtDelegatePrecision 一致
options.set_gpu_precision(GpuPrecision::Fp32)?;
# Ok(()) }
```

> **已知精度问题**：GPU 默认精度（FP16）可能导致分割类模型掩码出现明显数值劣化，
> 对数值敏感的模型应显式指定 `GpuPrecision::Fp32` 以保持与 CPU 一致的结果。
> 精度选项经 OpaqueOptions + TOML 载荷（`precision = 2`）传递，
> crate 内部已正确处理 NUL 结尾与所有权，无需调用方关心。

如需传递其它 GPU 选项，可使用 `Options::add_gpu_options(GpuOptionsToml)`：
key 的合法集合以 LiteRT `litert_gpu_options.h` 为准，未知 key 会被 C 侧解析器忽略。

## 模块总览

| 模块 | 说明 | 关键类型 |
|---|---|---|
| `environment` | 运行时环境与配置（OpenCL/EGL/WebGPU 上下文等） | `Environment`、`EnvironmentBuilder`、`OptionTag` |
| `types` | 模型、子图、签名、张量、布局与元素类型 | `Model`、`Subgraph`、`Signature`、`Tensor`、`Layout`、`ElementType` |
| `options` | 编译选项，含 GPU 精度 | `Options`、`GpuPrecision`、`GpuOptionsToml` |
| `accelerator` | 硬件加速器枚举与已注册加速器查询 | `Hardware`、`Accelerator` |
| `compiled_model` | 编译后模型：布局查询、动态 shape、同步/异步推理、指标 | `CompiledModel` |
| `tensor_buffer` | 张量缓冲区与零拷贝锁视图 | `TensorBuffer`、`TensorBufferType`、`TensorBufferRequirements` |
| `event` | GPU / NPU fence 同步事件 | `Event`、`EventType` |
| `metrics` | 指标集合与委托统计 | `Metrics`、`DelegationMetrics` |
| `profiler` | 性能分析器 | `Profiler`、`ProfiledEvent` |
| `op_code` | LiteRT 内置算子码枚举（与 C ABI 数值一致） | `OpCode` |
| `op_options` | 算子选项读写（按 C 头文件生成） | 自由函数 `get_*` / `set_*` |
| `error` | 统一错误类型 | `Error`、`Result` |
| `ffi` | bindgen 生成的原始 C ABI 绑定（高级用途） | `bindings` |

## 异步推理与事件

`CompiledModel::run_async` 返回 `bool`：为 `true` 表示加速器尚未写完输出缓冲区，
必须等待同步完成后再读取。最简单的做法是阻塞式读取（`lock_read` 内部会等待就绪）：

```rust,no_run
use litert_android::compiled_model::CompiledModel;
use litert_android::tensor_buffer::TensorBuffer;

# fn main() -> litert_android::Result<()> {
# let compiled: CompiledModel = unimplemented!();
# let input: TensorBuffer<'_> = unimplemented!();
# let output: TensorBuffer<'_> = unimplemented!();
if compiled.run_async(0, &[input], &[output])? {
    // 异步路径：lock_read 会阻塞直至输出就绪
}
let data = output.lock_read()?;
# Ok(()) }
```

如需非阻塞等待，可通过 [`TensorBuffer::event_fd`] 复制输出缓冲区关联的
sync fence fd（返回 `None` 表示未关联事件或事件类型不适用），
交给其它线程（epoll / poll / Looper）等待；也可用
`Event::from_sync_fence_fd(&env, fd, true)` 包装后 `wait(-1)?`。fd 归调用方所有，须自行关闭。

## 获取 LiteRT 运行时库（必需）

本 crate 的发布包只含源码，链接需要 LiteRT 官方预编译原生库（`libLiteRt.so` 及按需的
GPU 加速器插件），从 LiteRT C++ SDK 获取：

https://developers.google.com/edge/litert/next/cpp_sdk

```
<你的 LiteRT 库目录>/
├── android_arm64/   # arm64-v8a（来自 SDK 的 aarch64 目录）
│   ├── libLiteRt.so
│   ├── libLiteRtClGlAccelerator.so
│   └── libLiteRtWebGpuAccelerator.so
└── android_x86_64/  # x86_64
    └── ...
```

- `libLiteRt.so`：核心运行时，必需。
- `libLiteRtClGlAccelerator.so`：GPU（OpenGL/OpenCL）加速器，按需。
- `libLiteRtWebGpuAccelerator.so`：WebGPU 加速器，按需。

链接位置由 `build.rs` 决定：

1. 优先使用环境变量 `LITERT_LIB_DIR` 指定的目录；
2. 否则回退到仓库开发布局下的 `prebuilt/<abi>`（发布包中不存在该目录）。

```bash
LITERT_LIB_DIR=/path/to/litert/libs cargo ndk -t arm64-v8a build
```

App 侧还需把这些 `.so` 一并放入 `app/src/main/jniLibs/<abi>/`（或由 Gradle 复制），
否则运行时动态链接会失败。

## 配套演示模型

仓库的演示工程（`app/`）使用以下模型，放在 `app/src/main/assets/` 下。
其中 SAM 2.1 的两个 `.tflite` 体积较大，已被 `.gitignore` 排除，需自行放置；
校验和用于核对文件完整性。

| 文件 | 大小（字节） | 用途 | 输入 → 输出 |
|---|---|---|---|
| `mobilenet_v2.tflite` | 13,978,596 | 验证页图像分类 | `[1,224,224,3]` → `[1,1001]`（float32） |
| `sam/sam2_tiny_image_encoder_v2_fp16.tflite` | 80,278,528 | SAM 2.1 图像编码器 | `[1,3,1024,1024]` → 三级特征图 `[1,256,64,64]` / `[1,64,128,128]` / `[1,32,256,256]`（float32） |
| `sam/sam2_tiny_mask_decoder_v2_fp16.tflite` | 16,968,160 | SAM 2.1 掩码解码器 | 4 输入（image_embeddings `[1,256,64,64]`、sparse_prompt `[1,2,256]`、两级特征图）→ pred_masks `[1,3,256,256]` + iou_scores `[1,3]`（float32） |
| `sam/prompt_encode_const.bin` | 3,072 | 点提示编码常量（768 个小端 float32） | 非模型文件，供 host 侧点编码使用 |

SHA-256：

```
9f3bc29e38e90842a852bfed957dbf5e36f2d97a91dd17736b1e5c0aca8d3303  mobilenet_v2.tflite
9f87693052c7c9bee2271f86d947420d7409ef0c2bec36c1885335afab90f6be  sam/sam2_tiny_image_encoder_v2_fp16.tflite
80d668b19156c548f31a8c8eb3cc1da2127de36e24e96ef923467a1e54c99e76  sam/sam2_tiny_mask_decoder_v2_fp16.tflite
c1ac798f0cc0bd5e4b0dc94efe26f2f9dfe4d1d4cec141ab0350580ce7a48588  sam/prompt_encode_const.bin
```

## 编译步骤

### 1. 准备工具链

```bash
# 添加 Android 编译目标
rustup target add aarch64-linux-android x86_64-linux-android

# 安装 cargo-ndk（自动注入 NDK 交叉编译工具链参数）
cargo install cargo-ndk

# 指定 NDK（推荐 30.0.16248370）
export ANDROID_NDK_HOME=/path/to/android-ndk-r30
```

Windows PowerShell 下设置环境变量：

```powershell
$env:ANDROID_NDK_HOME = "D:\path\to\android-ndk-r30"
```

### 2. 检查本 crate

在 `rustlib/litert-android` 目录下验证绑定（需先设置 `LITERT_LIB_DIR`，见上文）：

```bash
cargo check --lib --target aarch64-linux-android
cargo check --lib --target x86_64-linux-android
```

本 crate 的 `crate-type` 为 `rlib`，不单独产出动态库；实际动态库由上层工程
（如仓库根 `rustlib/`）链接后生成。

### 3. 构建 Rust 动态库

在仓库根 `rustlib/` 目录下执行：

```bash
cargo ndk -t arm64-v8a -t x86_64 -P 29 -o ./jniLibs build --release
```

产物：

```
rustlib/jniLibs/
├── arm64-v8a/librustlib.so
└── x86_64/librustlib.so
```

其中 `-P 29` 指定 Android API 级别（与 App `minSdk 29` 一致）。

### 4. 构建 Android App

推荐直接通过 Gradle 构建，`buildRustLib` 任务会自动调用 `cargo ndk`，
并将 `librustlib.so` 与 LiteRT 动态库（`LITERT_LIB_DIR` 指向的目录，或仓库开发
布局下的 `prebuilt/`）一起拷贝到 `app/build/rustJniLibs/lib/<abi>/` 后打包：

```bash
# Linux / macOS
./gradlew :app:assembleDebug

# 仅构建并暂存原生库
./gradlew :app:buildRustLib
```

```powershell
# Windows
.\gradlew.bat :app:assembleDebug
```

若手动集成，可将 `librustlib.so` 与 `prebuilt/<abi>/` 下的 `.so`
一并放入 `app/src/main/jniLibs/<abi>/`（或由自定义 Gradle 任务复制）。

## API 稳定性

当前处于 **0.x 阶段**：公开 API 尚未稳定，**破坏性变更可能随 minor 版本发生**，
并在下述变更日志中记录。1.0 之后将遵循语义化版本（SemVer）：
补丁版本只修 bug，minor 版本向后兼容新增。

## 变更日志

### 0.1.0

- 首个版本：环境、模型加载、签名解析、CPU / GPU / NPU 加速器编译选项、
  同步 / 异步推理、张量缓冲区（零拷贝锁视图、sync fence fd）、
  委托指标与性能分析器、bindgen 原始绑定。
- 基于 LiteRT SDK 2.5.0。

## 维护者发布说明

- 发布需 `cargo publish --no-verify`：验证阶段会用宿主目标重新解包构建，
  而 `build.rs` 对非 Android 目标 fail-fast（Android-only 定位），验证必然失败。
  发布前应先在本地完成 `cargo check`（双 Android 目标）与真机冒烟验证。
- docs.rs 构建时通过 `DOCS_RS` 环境变量检测跳过原生库链接，仅生成文档。

## 平台限制

- 仅支持 Android（arm64-v8a / x86_64）；其它目标在 `build.rs` 阶段直接失败。
- 桌面端（Linux/macOS/Windows）无法 `cargo check` 本 crate —— 平台相关代码未做
  `cfg(target_os)` 隔离，这是与仓库根 `rustlib/` 其它 crate 的显著差异。
- GPU 推理要求设备支持 OpenGL ES / OpenCL；不支持时会回退或报错，取决于编译选项。

## License

Apache-2.0
