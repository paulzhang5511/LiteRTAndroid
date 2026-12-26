//! 头文件中声明为 `inline`、但运行时动态库未导出的函数的纯 Rust 等价实现。
//!
//! 这些函数在 C 侧由头文件内联展开，因此 ABI 上没有对应符号，
//! 必须由绑定层自行实现，否则链接会失败。

use super::bindings::{LiteRtLayout, LiteRtStatus};
use core::ffi::c_char;

/// `LiteRtStatus` 的字符串描述，等价于 C 头文件中的 `LiteRtGetStatusString`。
///
/// 返回 `'static` 字符串，覆盖 2.5.0 头文件中所有已定义状态码。
pub fn status_string(status: i32) -> &'static str {
    match status {
        LiteRtStatus::kLiteRtStatusOk => "kLiteRtStatusOk",
        LiteRtStatus::kLiteRtStatusErrorInvalidArgument => "kLiteRtStatusErrorInvalidArgument",
        LiteRtStatus::kLiteRtStatusErrorMemoryAllocationFailure => {
            "kLiteRtStatusErrorMemoryAllocationFailure"
        }
        LiteRtStatus::kLiteRtStatusErrorRuntimeFailure => "kLiteRtStatusErrorRuntimeFailure",
        LiteRtStatus::kLiteRtStatusErrorMissingInputTensor => "kLiteRtStatusErrorMissingInputTensor",
        LiteRtStatus::kLiteRtStatusErrorUnsupported => "kLiteRtStatusErrorUnsupported",
        LiteRtStatus::kLiteRtStatusErrorNotFound => "kLiteRtStatusErrorNotFound",
        LiteRtStatus::kLiteRtStatusErrorTimeoutExpired => "kLiteRtStatusErrorTimeoutExpired",
        LiteRtStatus::kLiteRtStatusErrorWrongVersion => "kLiteRtStatusErrorWrongVersion",
        LiteRtStatus::kLiteRtStatusErrorUnknown => "kLiteRtStatusErrorUnknown",
        LiteRtStatus::kLiteRtStatusErrorAlreadyExists => "kLiteRtStatusErrorAlreadyExists",
        LiteRtStatus::kLiteRtStatusErrorFailedPrecondition => {
            "kLiteRtStatusErrorFailedPrecondition"
        }
        LiteRtStatus::kLiteRtStatusCancelled => "kLiteRtStatusCancelled",
        LiteRtStatus::kLiteRtStatusErrorFileIO => "kLiteRtStatusErrorFileIO",
        LiteRtStatus::kLiteRtStatusErrorInvalidFlatbuffer => "kLiteRtStatusErrorInvalidFlatbuffer",
        LiteRtStatus::kLiteRtStatusErrorSerialization => "kLiteRtStatusErrorSerialization",
        LiteRtStatus::kLiteRtStatusErrorCompilation => "kLiteRtStatusErrorCompilation",
        LiteRtStatus::kLiteRtStatusErrorIndexOOB => "kLiteRtStatusErrorIndexOOB",
        LiteRtStatus::kLiteRtStatusErrorInvalidGraphInvariant => {
            "kLiteRtStatusErrorInvalidGraphInvariant"
        }
        LiteRtStatus::kLiteRtStatusErrorGraphModification => "kLiteRtStatusErrorGraphModification",
        LiteRtStatus::kLiteRtStatusErrorInvalidToolConfig => "kLiteRtStatusErrorInvalidToolConfig",
        LiteRtStatus::kLiteRtStatusLegalizeNoMatch => "kLiteRtStatusLegalizeNoMatch",
        LiteRtStatus::kLiteRtStatusErrorInvalidLegalization => "kLiteRtStatusErrorInvalidLegalization",
        LiteRtStatus::kLiteRtStatusPatternNoMatch => "kLiteRtStatusPatternNoMatch",
        LiteRtStatus::kLiteRtStatusInvalidTransformation => "kLiteRtStatusInvalidTransformation",
        LiteRtStatus::kLiteRtStatusErrorUnsupportedRuntimeVersion => {
            "kLiteRtStatusErrorUnsupportedRuntimeVersion"
        }
        LiteRtStatus::kLiteRtStatusErrorUnsupportedCompilerVersion => {
            "kLiteRtStatusErrorUnsupportedCompilerVersion"
        }
        LiteRtStatus::kLiteRtStatusErrorIncompatibleByteCodeVersion => {
            "kLiteRtStatusErrorIncompatibleByteCodeVersion"
        }
        LiteRtStatus::kLiteRtStatusErrorUnsupportedOpShapeInferer => {
            "kLiteRtStatusErrorUnsupportedOpShapeInferer"
        }
        LiteRtStatus::kLiteRtStatusErrorShapeInferenceFailed => {
            "kLiteRtStatusErrorShapeInferenceFailed"
        }
        _ => "kLiteRtStatusUnknown",
    }
}

/// 等价于 C 头文件中的 `LiteRtCompareApiVersion`。
///
/// 返回 1 表示 `version > reference`，-1 表示 `<`，0 表示相等。
pub fn compare_api_version(version: (i32, i32, i32), reference: (i32, i32, i32)) -> i32 {
    match version.cmp(&reference) {
        core::cmp::Ordering::Greater => 1,
        core::cmp::Ordering::Less => -1,
        core::cmp::Ordering::Equal => 0,
    }
}

/// 等价于 C 头文件中的 `LiteRtGetNumLayoutElements`。
///
/// 计算布局中的标量元素个数；若 rank 越界或含动态维度（<0）则返回错误码。
pub fn num_layout_elements(layout: &LiteRtLayout) -> Result<usize, i32> {
    let rank = layout.rank() as usize;
    if rank > 8 {
        return Err(LiteRtStatus::kLiteRtStatusErrorInvalidArgument);
    }
    let mut num: usize = 1;
    for i in 0..rank {
        let dim = layout.dimensions[i];
        if dim < 0 {
            return Err(LiteRtStatus::kLiteRtStatusErrorInvalidArgument);
        }
        let dim = dim as usize;
        if num != 0 && dim > usize::MAX / num {
            return Err(LiteRtStatus::kLiteRtStatusErrorInvalidArgument);
        }
        num = num.wrapping_mul(dim);
    }
    Ok(num)
}

/// 等价于 C 头文件中的 `LiteRtIsSameLayout`。
pub fn is_same_layout(a: &LiteRtLayout, b: &LiteRtLayout) -> Result<bool, i32> {
    let ra = a.rank() as usize;
    let rb = b.rank() as usize;
    if ra > 8 || rb > 8 {
        return Err(LiteRtStatus::kLiteRtStatusErrorInvalidArgument);
    }
    if ra != rb || a.has_strides() != b.has_strides() {
        return Ok(false);
    }
    if a.dimensions[..ra] != b.dimensions[..rb] {
        return Ok(false);
    }
    if a.has_strides() != 0 && a.strides[..ra] != b.strides[..rb] {
        return Ok(false);
    }
    Ok(true)
}

/// 便捷函数：把 C 字符串指针转为 `&str`（不复制）。
///
/// 返回的 `&str` 生命周期由调用方保证：底层缓冲必须由 LiteRT 持有且在使用期间有效。
/// 空指针返回 `None`；非合法 UTF-8 时同样返回 `None` 并输出 `warn` 日志
/// （模型元数据可能被第三方工具写入非 UTF-8 字节，这里不 panic、只记录）。
pub(crate) unsafe fn cstr_to_str<'a>(ptr: *const c_char) -> Option<&'a str> {
    if ptr.is_null() {
        return None;
    }
    match unsafe { core::ffi::CStr::from_ptr(ptr) }.to_str() {
        Ok(s) => Some(s),
        Err(_) => {
            log::warn!("LiteRT returned a non-UTF-8 C string, falling back to empty");
            None
        }
    }
}

/// 便捷函数：把 C 字符串指针转为 `Cow<str>`。
///
/// 合法 UTF-8 时零拷贝借用；非法 UTF-8 时按有损方式复制，避免直接丢弃信息。
pub(crate) unsafe fn cstr_to_cow<'a>(ptr: *const c_char) -> Option<std::borrow::Cow<'a, str>> {
    if ptr.is_null() {
        return None;
    }
    let cstr = unsafe { core::ffi::CStr::from_ptr(ptr) };
    Some(cstr.to_string_lossy())
}
