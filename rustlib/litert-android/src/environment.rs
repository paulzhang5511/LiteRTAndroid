//! LiteRT 运行时环境（[`Environment`]）及其配置选项。
//!
//! 环境持有整个进程共享的运行时状态（GPU/OpenCL 上下文、调度库目录等），
//! 必须比所有从它派生的 [`crate::types::Model`] 与 [`crate::compiled_model::CompiledModel`] 活得更久。

use crate::error::{check, non_null, Error, Result};
use crate::ffi::bindings;
use crate::ffi::shim;
use log::debug;
use core::ffi::c_char;
use core::ptr;
use std::sync::Mutex;

/// 环境选项标签。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionTag {
    /// 编译器插件动态库所在目录。
    CompilerPluginLibraryDir,
    /// Dispatch 动态库所在目录。
    DispatchLibraryDir,
    /// OpenCL 设备 ID。
    OpenClDeviceId,
    /// OpenCL 平台 ID。
    OpenClPlatformId,
    /// OpenCL 上下文句柄。
    OpenClContext,
    /// OpenCL 命令队列句柄。
    OpenClCommandQueue,
    /// EGL 显示句柄。
    EglDisplay,
    /// EGL 上下文句柄。
    EglContext,
    /// WebGPU 设备句柄。
    WebGpuDevice,
    /// WebGPU 队列句柄。
    WebGpuQueue,
    /// Metal 设备句柄。
    MetalDevice,
    /// Metal 命令队列句柄。
    MetalCommandQueue,
    /// Vulkan 环境句柄。
    VulkanEnvironment,
    /// 编译器缓存目录。
    CompilerCacheDir,
    /// 运行时动态库所在目录。
    RuntimeLibraryDir,
}

impl OptionTag {
    fn to_c(self) -> bindings::LiteRtEnvOptionTag::Type {
        use bindings::LiteRtEnvOptionTag as T;
        match self {
            OptionTag::CompilerPluginLibraryDir => T::kLiteRtEnvOptionTagCompilerPluginLibraryDir,
            OptionTag::DispatchLibraryDir => T::kLiteRtEnvOptionTagDispatchLibraryDir,
            OptionTag::OpenClDeviceId => T::kLiteRtEnvOptionTagOpenClDeviceId,
            OptionTag::OpenClPlatformId => T::kLiteRtEnvOptionTagOpenClPlatformId,
            OptionTag::OpenClContext => T::kLiteRtEnvOptionTagOpenClContext,
            OptionTag::OpenClCommandQueue => T::kLiteRtEnvOptionTagOpenClCommandQueue,
            OptionTag::EglDisplay => T::kLiteRtEnvOptionTagEglDisplay,
            OptionTag::EglContext => T::kLiteRtEnvOptionTagEglContext,
            OptionTag::WebGpuDevice => T::kLiteRtEnvOptionTagWebGpuDevice,
            OptionTag::WebGpuQueue => T::kLiteRtEnvOptionTagWebGpuQueue,
            OptionTag::MetalDevice => T::kLiteRtEnvOptionTagMetalDevice,
            OptionTag::MetalCommandQueue => T::kLiteRtEnvOptionTagMetalCommandQueue,
            OptionTag::VulkanEnvironment => T::kLiteRtEnvOptionTagVulkanEnvironment,
            OptionTag::CompilerCacheDir => T::kLiteRtEnvOptionTagCompilerCacheDir,
            OptionTag::RuntimeLibraryDir => T::kLiteRtEnvOptionTagRuntimeLibraryDir,
        }
    }
}

/// 环境选项值。
#[derive(Debug, Clone, PartialEq)]
pub enum OptionValue {
    /// 布尔值。
    Bool(bool),
    /// 64 位整数。
    Int(i64),
    /// 64 位浮点数。
    Real(f64),
    /// 字符串。
    Str(String),
    /// 原始指针（调用方负责其生命周期）。
    Ptr(*const core::ffi::c_void),
}

/// 把选项值转换为 C 表示；字符串需要额外持有 `CString` 存储。
fn option_to_c(value: &OptionValue) -> Result<(bindings::LiteRtAny, Option<std::ffi::CString>)> {
    use bindings::LiteRtAnyType as T;
    let mut any = bindings::LiteRtAny {
        type_: T::kLiteRtAnyTypeNone,
        __bindgen_anon_1: bindings::LiteRtAny__bindgen_ty_1 { int_value: 0 },
    };
    let mut storage = None;
    match value {
        OptionValue::Bool(v) => {
            any.type_ = T::kLiteRtAnyTypeBool;
            any.__bindgen_anon_1.bool_value = *v;
        }
        OptionValue::Int(v) => {
            any.type_ = T::kLiteRtAnyTypeInt;
            any.__bindgen_anon_1.int_value = *v;
        }
        OptionValue::Real(v) => {
            any.type_ = T::kLiteRtAnyTypeReal;
            any.__bindgen_anon_1.real_value = *v;
        }
        OptionValue::Str(s) => {
            let c = std::ffi::CString::new(s.as_str()).map_err(|_| Error::InvalidArgument)?;
            any.type_ = T::kLiteRtAnyTypeString;
            any.__bindgen_anon_1.str_value = c.as_ptr();
            storage = Some(c);
        }
        OptionValue::Ptr(p) => {
            any.type_ = T::kLiteRtAnyTypeVoidPtr;
            any.__bindgen_anon_1.ptr_value = *p;
        }
    }
    Ok((any, storage))
}

/// 把 `(tag, value)` 列表转换为 C 选项数组，同时返回需要保活的字符串存储。
fn options_to_c(
    options: &[(OptionTag, OptionValue)],
) -> Result<(Vec<bindings::LiteRtEnvOption>, Vec<std::ffi::CString>)> {
    let mut storage = Vec::new();
    let mut raw = Vec::with_capacity(options.len());
    for (tag, value) in options {
        let (any, cstr) = option_to_c(value)?;
        if let Some(c) = cstr {
            storage.push(c);
        }
        raw.push(bindings::LiteRtEnvOption { tag: tag.to_c(), value: any });
    }
    // 字符串指针在 CString 被移动进 `storage` 后仍然有效（堆分配），
    // 但为保证安全，这里按顺序重新绑定一次。
    let mut si = 0usize;
    for (idx, (_, value)) in options.iter().enumerate() {
        if matches!(value, OptionValue::Str(_)) {
            raw[idx].value.__bindgen_anon_1.str_value = storage[si].as_ptr();
            si += 1;
        }
    }
    Ok((raw, storage))
}

/// 环境构建器。
#[derive(Default)]
pub struct EnvironmentBuilder {
    options: Vec<(OptionTag, OptionValue)>,
}

impl EnvironmentBuilder {
    /// 创建空构建器。
    pub fn new() -> Self {
        Self { options: Vec::new() }
    }

    /// 追加一个选项。
    #[must_use]
    pub fn add_option(mut self, tag: OptionTag, value: OptionValue) -> Self {
        self.options.push((tag, value));
        self
    }

    /// 构建环境。
    ///
    /// 把累积的选项列表一次性转换为 C 数组并调用 `LiteRtCreateEnvironment`。
    /// 字符串型选项的 `CString` 存储由局部 `_storage` 持有，在 C 调用期间
    /// 保持存活；C 侧在本次调用内完成选项拷贝，调用返回后即不再引用这些指针，
    /// 因此无需延长存储生命周期。
    ///
    /// 成功时输出一条 `info` 日志（含选项数量）；失败信息由 [`check`] 统一
    /// 以 `warn` 记录。
    pub fn build(self) -> Result<Environment> {
        let (raw_options, _storage) = options_to_c(&self.options)?;
        let num_options = raw_options.len();
        let mut raw: bindings::LiteRtEnvironment = ptr::null_mut();
        let status = unsafe {
            bindings::LiteRtCreateEnvironment(
                num_options as i32,
                raw_options.as_ptr(),
                &mut raw,
            )
        };
        check(status)?;
        let raw = non_null(raw, "LiteRtEnvironment")?;
        log::info!(
            "LiteRT environment created (num_options={})",
            num_options
        );
        Ok(Environment { raw, mutex: Mutex::new(()) })
    }
}

/// LiteRT 运行时环境。
pub struct Environment {
    raw: bindings::LiteRtEnvironment,
    mutex: Mutex<()>,
}

// SAFETY: `LiteRtEnvironment` 内部状态由 LiteRT 运行时管理，
// 跨线程访问通过 `mutex` 串行化。
unsafe impl Send for Environment {}
unsafe impl Sync for Environment {}

impl Environment {
    /// 使用默认选项构建环境。
    pub fn build_default() -> Result<Self> {
        EnvironmentBuilder::new().build()
    }

    /// 原始句柄。
    pub fn raw(&self) -> bindings::LiteRtEnvironment {
        self.raw
    }

    pub(crate) fn lock(&self) -> std::sync::MutexGuard<'_, ()> {
        self.mutex.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// 向已有环境追加选项。
    ///
    /// `overwrite` 为 true 时覆盖同标签的既有选项，否则跳过。
    /// 注意：部分选项（如 OpenCL 上下文）在环境已被使用后追加可能失败，
    /// 失败时由 [`check`] 以 `warn` 记录状态码。
    pub fn add_options(&self, options: &[(OptionTag, OptionValue)], overwrite: bool) -> Result<()> {
        let (raw_options, _storage) = options_to_c(options)?;
        let _g = self.lock();
        let status = unsafe {
            bindings::LiteRtAddEnvironmentOptions(
                self.raw,
                raw_options.len() as i32,
                raw_options.as_ptr(),
                overwrite,
            )
        };
        check(status)?;
        debug!(
            "appended {} environment options (overwrite={})",
            raw_options.len(),
            overwrite
        );
        Ok(())
    }

    /// 环境是否支持 FP16。
    pub fn supports_fp16(&self) -> Result<bool> {
        let mut v = false;
        let _g = self.lock();
        let status = unsafe { bindings::LiteRtEnvironmentSupportsFP16(self.raw, &mut v) };
        check(status)?;
        Ok(v)
    }

    /// 环境是否支持 OpenCL / OpenGL 互操作。
    pub fn supports_cl_gl_interop(&self) -> Result<bool> {
        let mut v = false;
        let _g = self.lock();
        let status =
            unsafe { bindings::LiteRtEnvironmentSupportsClGlInterop(self.raw, &mut v) };
        check(status)?;
        Ok(v)
    }

    /// 环境是否支持 AHWB / OpenCL 互操作。
    pub fn supports_ahwb_cl_interop(&self) -> Result<bool> {
        let mut v = false;
        let _g = self.lock();
        let status =
            unsafe { bindings::LiteRtEnvironmentSupportsAhwbClInterop(self.raw, &mut v) };
        check(status)?;
        Ok(v)
    }

    /// 环境是否支持 AHWB / OpenGL 互操作。
    pub fn supports_ahwb_gl_interop(&self) -> Result<bool> {
        let mut v = false;
        let _g = self.lock();
        let status =
            unsafe { bindings::LiteRtEnvironmentSupportsAhwbGlInterop(self.raw, &mut v) };
        check(status)?;
        Ok(v)
    }

    /// 环境是否已创建 GPU 环境。
    pub fn has_gpu_environment(&self) -> bool {
        let mut v = false;
        let _g = self.lock();
        unsafe { bindings::LiteRtEnvironmentHasGpuEnvironment(self.raw, &mut v) };
        v
    }

    /// 运行时 ABI 版本字符串（例如 "2.4.1"）。
    pub fn runtime_abi_version() -> Result<String> {
        let mut ptr_v: *const c_char = ptr::null();
        let status = unsafe { bindings::LiteRtGetRuntimeAbiVersion(&mut ptr_v) };
        check(status)?;
        Ok(unsafe { shim::cstr_to_cow(ptr_v) }.map(|s| s.into_owned()).unwrap_or_default())
    }

    /// 列出环境中可用的硬件加速器。
    ///
    /// 实现说明：C API 以"加速器节点"为枚举单位，单个节点可同时声明多种
    /// 硬件支持（位标志）。这里逐节点查询其 `hardware_support` 位标志，
    /// 展开为 [`Hardware`] 列表；同一硬件可能在多个节点出现，结果不去重。
    ///
    /// 结果以 `debug` 日志输出（含节点数与展开后的硬件类型），便于在
    /// Logcat 中确认 NPU/GPU 插件是否被运行时成功加载。
    pub fn available_accelerators(&self) -> Result<Vec<crate::accelerator::Hardware>> {
        use crate::accelerator::Hardware;
        let _g = self.lock();
        let mut n: usize = 0;
        let status = unsafe { bindings::LiteRtGetNumAccelerators(self.raw, &mut n) };
        check(status)?;
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let mut accel: bindings::LiteRtAccelerator = ptr::null_mut();
            let status = unsafe { bindings::LiteRtGetAccelerator(self.raw, i, &mut accel) };
            check(status)?;
            let mut hw: i32 = 0;
            let status = unsafe { bindings::LiteRtGetAcceleratorHardwareSupport(accel, &mut hw) };
            check(status)?;
            debug!("accelerator node {}: hardware_support=0x{:x}", i, hw);
            for candidate in [Hardware::CPU, Hardware::GPU, Hardware::NPU] {
                if hw & candidate.raw() != 0 {
                    out.push(candidate);
                }
            }
        }
        debug!("available accelerators: {:?} (num_nodes={})", out, n);
        Ok(out)
    }
}

impl Drop for Environment {
    /// 析构环境。
    ///
    /// 调用方必须保证：所有由本环境派生的 Model / CompiledModel 均已先于
    /// 环境释放（Rust 的词法作用域通常天然保证这一点，`Arc` 共享时需额外注意）。
    ///
    /// 以 `debug` 日志记录销毁动作，便于在排查"环境先于模型释放"导致的
    /// use-after-free 时确认析构顺序。
    fn drop(&mut self) {
        if !self.raw.is_null() {
            debug!("destroying LiteRT environment");
            unsafe { bindings::LiteRtDestroyEnvironment(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}
