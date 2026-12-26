//! # LiteRT 2.5.0 Rust 绑定（Android）
//!
//! 本 crate 为 LiteRT C API（2.5.0 头文件 ABI）提供安全、惯用的 Rust 封装，
//! 覆盖模型加载、编译、张量缓冲区、事件、指标与分析器等核心能力，
//! 并随包分发 Android（arm64-v8a / x86_64）预编译原生库，零配置即可链接。
//!
//! ## 分层
//! - [`ffi`]：bindgen 生成的原始 C ABI 绑定，以及 4 个头文件内联函数的 Rust 等价实现。
//! - [`environment`]：运行时环境与配置选项。
//! - [`types`]：模型、子图、签名、张量与算子视图。
//! - [`options`]：编译选项（含 GPU 精度）。
//! - [`compiled_model`]：编译后的模型与推理执行。
//! - [`tensor_buffer`]：张量缓冲区与零拷贝锁视图。
//! - [`event`]：同步事件。
//! - [`metrics`]：指标采集。
//! - [`profiler`]：性能分析器。
//! - [`accelerator`]：硬件加速器信息。
//! - [`op_code`] / [`op_options`]：算子码与算子选项（高级用途）。
//! - [`error`]：统一错误类型。
//!
//! ## 示例
//! ```no_run
//! use litert_android::environment::Environment;
//! use litert_android::options::Options;
//! use litert_android::compiled_model::CompiledModel;
//! use litert_android::types::Model;
//!
//! # fn main() -> litert_android::error::Result<()> {
//! let env = Environment::build_default()?;
//! let mut model = Model::from_file(&env, std::path::Path::new("/path/to/model.tflite"))?;
//! let options = Options::create_with_accelerator(litert_android::accelerator::Hardware::CPU)?;
//! let compiled = CompiledModel::create(&env, &mut model, &options)?;
//! println!("last inference: {:?} ns", compiled.last_inference_duration()?);
//! # Ok(()) }
//! ```
//!
//! ## 说明
//! - 目标平台仅支持 Android（arm64-v8a / x86_64），构建脚本会拒绝其它目标；
//! - 预编译库位于 crate 内 `prebuilt/` 目录，也可通过 `LITERT_LIB_DIR` 覆盖；
//!
//! ## 日志约定
//! 本 crate 的运行时日志经 `log` crate 输出（文案一律为英文），自身不初始化
//! logger；Android 上由 JNI 桥一侧经 `android_logger` 桥接到 Logcat。
//! 级别划分：
//! - `warn`：所有 FFI 调用失败（含状态码与调用点 `file:line`）、空指针、
//!   事件等待超时等异常现场；
//! - `info`：生命周期关键节点（环境创建、模型加载、模型编译，含耗时）；
//! - `debug`：高频与细节路径（每次推理耗时、缓冲区创建/加锁、加速器枚举、
//!   指标与分析器读数），默认级别下不会刷屏。

pub mod accelerator;
pub mod compiled_model;
pub mod environment;
pub mod error;
pub mod event;
pub mod ffi;
pub mod metrics;
pub mod op_code;
pub mod op_options;
pub mod options;
pub mod profiler;
pub mod tensor_buffer;
pub mod types;

pub use error::{Error, Result};
