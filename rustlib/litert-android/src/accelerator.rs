//! 加速器（CPU / GPU / NPU）枚举与查询。

use crate::error::Result;
use crate::ffi::bindings;

/// 硬件加速器类型，可作为位标志组合。
///
/// 对应 C 侧 `LiteRtHwAccelerators` 位标志：编译选项允许多个硬件叠加
/// （如 CPU | GPU 表示优先 GPU、失败回落 CPU）。[`Hardware::raw`]
/// 返回的就是可直接写入 `LiteRtSetOptionsHardwareAccelerators` 的位标志值。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hardware {
    /// 无加速（纯 CPU 回退）。
    None,
    /// CPU。
    CPU,
    /// GPU。
    GPU,
    /// NPU。
    NPU,
}

impl Hardware {
    /// 转换为 C 位标志。
    pub const fn raw(self) -> i32 {
        match self {
            Hardware::None => bindings::LiteRtHwAccelerators::kLiteRtHwAcceleratorNone,
            Hardware::CPU => bindings::LiteRtHwAccelerators::kLiteRtHwAcceleratorCpu,
            Hardware::GPU => bindings::LiteRtHwAccelerators::kLiteRtHwAcceleratorGpu,
            Hardware::NPU => bindings::LiteRtHwAccelerators::kLiteRtHwAcceleratorNpu,
        }
    }
}

/// 已注册加速器的只读信息视图。
///
/// 借用视图，不拥有底层 `LiteRtAccelerator` 句柄：句柄归
/// [`crate::environment::Environment`] 所有，本类型仅在环境存续期间有效
/// （由 `from_raw` 的 Safety 约束保证）。
pub struct Accelerator {
    raw: bindings::LiteRtAccelerator,
}

impl Accelerator {
    /// 从裸句柄包装（不取得所有权）。
    ///
    /// # Safety
    ///
    /// `raw` 必须是有效的 `LiteRtAccelerator`，且在返回值的生命周期内保持有效。
    pub unsafe fn from_raw(raw: bindings::LiteRtAccelerator) -> Self {
        Self { raw }
    }

    /// 原始句柄。
    pub fn raw(&self) -> bindings::LiteRtAccelerator {
        self.raw
    }

    /// 加速器名称。
    pub fn name(&self) -> Result<String> {
        let mut ptr_name: *const core::ffi::c_char = core::ptr::null();
        let status = unsafe { bindings::LiteRtGetAcceleratorName(self.raw, &mut ptr_name) };
        crate::error::check(status)?;
        Ok(unsafe { crate::ffi::shim::cstr_to_cow(ptr_name) }
            .map(|s| s.into_owned())
            .unwrap_or_default())
    }

    /// 加速器 ID。
    pub fn id(&self) -> Result<usize> {
        let mut id: bindings::LiteRtAcceleratorId = 0;
        let status = unsafe { bindings::LiteRtGetAcceleratorId(self.raw, &mut id) };
        crate::error::check(status)?;
        Ok(id)
    }

    /// 加速器版本。
    pub fn version(&self) -> Result<(i32, i32, i32)> {
        let mut v = bindings::LiteRtApiVersion { major: 0, minor: 0, patch: 0 };
        let status = unsafe { bindings::LiteRtGetAcceleratorVersion(self.raw, &mut v) };
        crate::error::check(status)?;
        Ok((v.major, v.minor, v.patch))
    }

    /// 该加速器支持的硬件位标志。
    pub fn hardware_support(&self) -> Result<i32> {
        let mut hw: i32 = 0;
        let status =
            unsafe { bindings::LiteRtGetAcceleratorHardwareSupport(self.raw, &mut hw) };
        crate::error::check(status)?;
        Ok(hw)
    }
}
