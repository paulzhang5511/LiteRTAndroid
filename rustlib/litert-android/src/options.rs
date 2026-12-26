//! 编译选项（[`Options`]）。
//!
//! 除硬件加速器选择外，还支持通过 OpaqueOptions 机制向特定加速器传递
//! 额外配置：GPU 选项以 TOML 载荷（标识符 `"gpu_options"`）附加，
//! 由 `libLiteRtClGlAccelerator.so` 在编译期解析。
//!
//! # 示例
//!
//! ```no_run
//! use litert_android::accelerator::Hardware;
//! use litert_android::options::{GpuPrecision, Options};
//!
//! # fn main() -> litert_android::Result<()> {
//! let mut options = Options::create_with_accelerator(Hardware::GPU)?;
//! options.set_gpu_precision(GpuPrecision::Fp32)?;
//! # Ok(()) }
//! ```
//!
//! # 已知精度问题
//!
//! GPU 后端默认使用 FP16 计算，对分割等数值敏感模型可能造成明显精度损失。
//! 显式设置 [`GpuPrecision::Fp32`] 可恢复与 CPU 一致的数值结果。

use crate::accelerator::Hardware;
use crate::error::{check, non_null, Result};
use crate::ffi::bindings;
use log::{debug, info};
use std::ffi::CString;
use std::ptr;

/// GPU 选项的 OpaqueOptions 标识符（与 LiteRT C API `LrtGetGpuOptionsIdentifier()` 一致）。
const GPU_OPTIONS_IDENTIFIER: &str = "gpu_options";

/// GPU 计算精度。
///
/// 对应 C API 的 `LiteRtDelegatePrecision` 枚举。
///
/// 默认（`Default`/`Fp16`）使用 FP16 存储与计算，吞吐高但数值精度有限；
/// 对分割、超分等对中间激活值敏感的模型，建议使用 [`GpuPrecision::Fp32`]。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuPrecision {
    /// 默认精度（由后端决定，通常为 FP16）。
    Default = 0,
    /// FP16 半精度。
    Fp16 = 1,
    /// FP32 单精度。
    Fp32 = 2,
    /// FP16 存储与计算，FP32 累加（仅影响部分算子）。
    Fp16WithFp32Accum = 3,
}

/// GPU 选项的 TOML 载荷，附加到编译选项后由 GPU 加速器解析。
///
/// 载荷为 LiteRT 内置 TOML 解析器可读的 `key = value` 行集合，
/// 由 [`Options::set_gpu_precision`] 等方法构造。
#[derive(Debug, Default)]
pub struct GpuOptionsToml {
    lines: Vec<String>,
}

impl GpuOptionsToml {
    /// 创建空的 GPU 选项载荷。
    pub fn new() -> Self {
        Self::default()
    }

    /// 追加一个整型选项（如 `precision`）。
    ///
    /// key/value 的合法性由 C 侧解析器校验，未知 key 会被忽略。
    pub fn set_int(&mut self, key: &str, value: i64) -> &mut Self {
        self.lines.push(format!("{key} = {value}\n"));
        self
    }

    /// 追加一个布尔选项。
    pub fn set_bool(&mut self, key: &str, value: bool) -> &mut Self {
        self.lines.push(format!("{key} = {}\n", if value { "true" } else { "false" }));
        self
    }

    /// 追加一个字符串选项。
    pub fn set_string(&mut self, key: &str, value: &str) -> &mut Self {
        self.lines.push(format!("{key} = \"{value}\"\n"));
        self
    }

    /// 渲染为 TOML 字符串。
    fn render(&self) -> String {
        self.lines.concat()
    }
}

/// OpaqueOptions 安全封装：仅当生命周期仍归 Rust 侧时持有引用。
///
/// 本结构不拥有任何资源：payload 字符串的所有权要么已移交给 C 侧析构回调
/// （附加到 [`Options`] 成功后由其级联释放），要么在构造失败时已自行回收。
struct OpaqueOptions {
    /// C 侧节点句柄；附加到 `Options` 成功后置空（所有权移交，Drop 不再析构）。
    raw: Option<bindings::LiteRtOpaqueOptions>,
}

/// OpaqueOptions 的 C 侧析构回调：把 `*mut c_char` 还原为 [`CString`] 并释放。
///
/// # Safety
///
/// `data` 必须来自 `OpaqueOptions` 构造时的 `CString::into_raw`，
/// 且每个指针只可被回调消费一次（由 OpaqueOptions 节点唯一持有保证）。
unsafe extern "C" fn payload_destructor(data: *mut core::ffi::c_void) {
    if !data.is_null() {
        drop(unsafe { CString::from_raw(data as *mut core::ffi::c_char) });
    }
}

impl OpaqueOptions {
    /// C 侧节点句柄（附加前有效）。
    fn raw(&self) -> bindings::LiteRtOpaqueOptions {
        self.raw.unwrap_or_else(core::ptr::null_mut)
    }

    /// 以指定标识符与 TOML 字符串载荷构造 OpaqueOptions。
    ///
    /// 成功后 payload 的所有权移交给 C 侧（析构回调负责释放），
    /// 因此本类型实例仅作临时句柄使用，不可长期持有。
    fn create(identifier: &str, payload: String) -> Result<Self> {
        // C 侧以 NUL 结尾的 C 字符串解析标识符与载荷（LiteRT TOML 解析器），
        // 必须用 CString 传递；析构回调负责释放。
        let identifier = CString::new(identifier).map_err(|_| {
            crate::error::Error::InvalidArgument
        })?;
        let payload = CString::new(payload).map_err(|_| {
            crate::error::Error::InvalidArgument
        })?;
        let raw_payload = payload.into_raw();
        let mut raw: bindings::LiteRtOpaqueOptions = ptr::null_mut();
        let status = unsafe {
            bindings::LiteRtCreateOpaqueOptions(
                identifier.as_ptr(),
                raw_payload.cast(),
                Some(payload_destructor),
                &mut raw,
            )
        };
        if let Err(e) = check(status) {
            // 创建失败时回调不会被调用，需要自行回收字符串。
            unsafe { drop(CString::from_raw(raw_payload)) };
            return Err(e);
        }
        debug_assert!(!raw.is_null());
        Ok(Self { raw: Some(raw) })
    }
}

impl Drop for OpaqueOptions {
    fn drop(&mut self) {
        // 附加成功时所有权已移交（Drop 期间不做任何事）；
        // 附加失败时需要析构节点，由回调释放 payload。
        if let Some(raw) = self.raw.take() {
            unsafe { bindings::LiteRtDestroyOpaqueOptions(raw) };
        }
    }
}

/// 模型编译选项。
pub struct Options {
    raw: bindings::LiteRtOptions,
}

impl Options {
    /// 创建默认编译选项。
    #[allow(clippy::should_implement_trait)]
    pub fn default() -> Result<Self> {
        let mut raw: bindings::LiteRtOptions = ptr::null_mut();
        let status = unsafe { bindings::LiteRtCreateOptions(&mut raw) };
        check(status)?;
        Ok(Self { raw: non_null(raw, "LiteRtOptions")? })
    }

    /// 创建并指定硬件加速器的编译选项。
    ///
    /// 成功时以 `info` 记录所选硬件位标志，便于对照后续编译日志确认
    /// 委托是否真正生效（例如 NPU 不存在时编译仍会成功但回落 CPU）。
    pub fn create_with_accelerator(accelerator: Hardware) -> Result<Self> {
        let options = Self::default()?;
        let status = unsafe {
            bindings::LiteRtSetOptionsHardwareAccelerators(options.raw, accelerator.raw())
        };
        check(status)?;
        info!(
            "compile options created with hardware accelerators (flags=0x{:x})",
            accelerator.raw()
        );
        Ok(options)
    }

    /// 原始句柄。
    pub fn raw(&self) -> bindings::LiteRtOptions {
        self.raw
    }

    /// 设置硬件加速器。
    pub fn set_hardware_accelerators(&self, accelerator: Hardware) -> Result<()> {
        let status = unsafe {
            bindings::LiteRtSetOptionsHardwareAccelerators(self.raw, accelerator.raw())
        };
        check(status)
    }

    /// 读取硬件加速器位标志。
    pub fn hardware_accelerators(&self) -> Result<i32> {
        let mut hw: i32 = 0;
        let status = unsafe { bindings::LiteRtGetOptionsHardwareAccelerators(self.raw, &mut hw) };
        check(status)?;
        Ok(hw)
    }

    /// 设置 GPU 计算精度（经 TOML 载荷 + OpaqueOptions 传递给 GPU 加速器）。
    ///
    /// 仅对 GPU 加速生效；CPU 编译调用此方法为无操作的成功。
    ///
    /// # 示例
    /// ```no_run
    /// # use litert_android::options::{GpuPrecision, Options};
    /// # fn main() -> litert_android::Result<()> {
    /// let mut options = Options::create_with_accelerator(
    ///     litert_android::accelerator::Hardware::GPU)?;
    /// options.set_gpu_precision(GpuPrecision::Fp32)?;
    /// # Ok(()) }
    /// ```
    ///
    /// # 精度注意事项
    /// GPU 后端默认 FP16 计算，分割类模型可能出现明显数值劣化。
    /// 对数值敏感的模型应显式指定 [`GpuPrecision::Fp32`]。
    pub fn set_gpu_precision(&mut self, precision: GpuPrecision) -> Result<()> {
        debug!("setting GPU precision: {:?}", precision);
        let mut toml = GpuOptionsToml::new();
        toml.set_int("precision", precision as i64);
        self.add_gpu_options(toml)
    }

    /// 追加自定义 GPU 选项（TOML 载荷）。
    ///
    /// key 的合法集合以 LiteRT `litert_gpu_options.h` 为准，未知 key 会被 C 侧解析器忽略。
    ///
    /// # 所有权移交
    /// 附加成功后，OpaqueOptions 节点的生命周期归 C 侧 `LiteRtOptions` 所有，
    /// 在 `Options::drop` 时随 `LiteRtDestroyOptions` 级联释放（其间会回调
    /// `payload_destructor` 释放 TOML 字符串）——Rust 侧在此处
    /// `mem::forget` 临时句柄，避免双重释放。
    pub fn add_gpu_options(&mut self, toml: GpuOptionsToml) -> Result<()> {
        let opaque = OpaqueOptions::create(GPU_OPTIONS_IDENTIFIER, toml.render())?;
        let status = unsafe { bindings::LiteRtAddOpaqueOptions(self.raw, opaque.raw()) };
        if let Err(e) = check(status) {
            // 附加失败：先析构节点避免泄漏（回调会释放 payload），再返回错误。
            drop(opaque);
            return Err(e);
        }
        // 附加成功：节点生命周期归 `LiteRtOptions`（Drop 时级联释放），
        // 这里跳过本地析构，避免双重释放。
        core::mem::forget(opaque);
        debug!("attached gpu_options payload to compile options");
        Ok(())
    }
}

impl Drop for Options {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            // LiteRtDestroyOptions 会级联调用 LiteRtDestroyOpaqueOptions，
            // 由 C 侧析构回调统一释放 payload，Rust 侧不需要再释放。
            unsafe { bindings::LiteRtDestroyOptions(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}
