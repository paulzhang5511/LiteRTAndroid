//! 错误类型与状态码转换。
//!
//! # 错误模型
//!
//! LiteRT C API 统一以 `int32_t` 状态码报告成功/失败（0 表示成功），
//! 不使用 errno，也不提供异常机制。本模块负责两件事：
//!
//! 1. **状态码映射**：[`Error::from_status`] 把 C 状态码映射为 Rust 侧的
//!    [`Error`] 枚举。常见状态码一一对应到语义化变体（如
//!    `kLiteRtStatusErrorNotFound` → [`Error::NotFound`]）；不常出现的状态码
//!    归并为 [`Error::Other(code, name)`]，保留原始数值与 C 侧符号名，便于排查。
//! 2. **统一检查入口**：[`check`] 是整个 crate 所有 FFI 调用的唯一"咽喉"——
//!    每次跨 C 边界调用返回后都经过它校验。因此这里也是集中打日志的位置：
//!    任何非 0 状态码都会输出一条英文 `warn` 日志，包含状态码数值、C 侧
//!    符号名，以及 `#[track_caller]` 捕获的 Rust 调用点（文件:行号），
//!    便于在 Logcat 中直接定位到发起失败的绑定层代码。
//!
//! # 日志约定
//!
//! - 日志统一经 `log` crate 输出，由宿主（JNI 桥）经 `android_logger`
//!     桥接到 Logcat；本 crate 自身不初始化 logger。
//! - 所有日志文案为英文（与代码注释的中文约定分离，见仓库 AGENTS.md）。
//! - 级别约定：`error` 用于不可恢复的资源泄漏/双重释放类问题；
//!   `warn` 用于所有 FFI 调用失败与空指针；`info` 用于生命周期关键节点
//!   （环境创建、模型加载/编译）；`debug` 用于高频路径（每次推理、缓冲区
//!   创建/加锁），避免污染默认日志级别。

use crate::ffi::shim;

/// 统一错误类型。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// 参数非法。
    #[error("invalid argument")]
    InvalidArgument,
    /// 内存分配失败。
    #[error("memory allocation failure")]
    MemoryAllocationFailure,
    /// 运行时失败。
    #[error("runtime failure")]
    RuntimeFailure,
    /// 缺少输入张量。
    #[error("missing input tensor")]
    MissingInput,
    /// 不支持的操作。
    #[error("unsupported")]
    Unsupported,
    /// 未找到。
    #[error("not found")]
    NotFound,
    /// 超时。
    #[error("timeout expired")]
    TimeoutExpired,
    /// 版本错误。
    #[error("wrong version")]
    WrongVersion,
    /// 未知错误。
    #[error("unknown error")]
    Unknown,
    /// 已存在。
    #[error("already exists")]
    AlreadyExists,
    /// 前置条件失败。
    #[error("failed precondition")]
    FailedPrecondition,
    /// 已取消。
    #[error("cancelled")]
    Cancelled,
    /// 文件 IO 错误。
    #[error("file io error")]
    FileIo,
    /// 序列化错误。
    #[error("serialization error")]
    Serialization,
    /// 编译错误。
    #[error("compilation error")]
    Compilation,
    /// 其他 LiteRT 状态码。
    #[error("litert error {0}: {1}")]
    Other(i32, &'static str),
    /// 传入空指针。
    #[error("null pointer: {0}")]
    NullPointer(&'static str),
    /// 字符串不是合法 UTF-8。
    #[error("invalid utf-8 string")]
    Utf8,
    /// 句柄已被释放。
    #[error("handle already released")]
    Released,
}

/// 结果别名。
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// 由 LiteRT 原始状态码构造错误。
    pub(crate) fn from_status(status: i32) -> Self {
        use crate::ffi::bindings::LiteRtStatus;
        match status {
            LiteRtStatus::kLiteRtStatusOk => Error::Unknown,
            LiteRtStatus::kLiteRtStatusErrorInvalidArgument => Error::InvalidArgument,
            LiteRtStatus::kLiteRtStatusErrorMemoryAllocationFailure => {
                Error::MemoryAllocationFailure
            }
            LiteRtStatus::kLiteRtStatusErrorRuntimeFailure => Error::RuntimeFailure,
            LiteRtStatus::kLiteRtStatusErrorMissingInputTensor => Error::MissingInput,
            LiteRtStatus::kLiteRtStatusErrorUnsupported => Error::Unsupported,
            LiteRtStatus::kLiteRtStatusErrorNotFound => Error::NotFound,
            LiteRtStatus::kLiteRtStatusErrorTimeoutExpired => Error::TimeoutExpired,
            LiteRtStatus::kLiteRtStatusErrorWrongVersion => Error::WrongVersion,
            LiteRtStatus::kLiteRtStatusErrorUnknown => Error::Unknown,
            LiteRtStatus::kLiteRtStatusErrorFileIO => Error::FileIo,
            LiteRtStatus::kLiteRtStatusErrorSerialization => Error::Serialization,
            LiteRtStatus::kLiteRtStatusCancelled => Error::Cancelled,
            LiteRtStatus::kLiteRtStatusErrorAlreadyExists => Error::AlreadyExists,
            LiteRtStatus::kLiteRtStatusErrorUnsupportedRuntimeVersion => Error::WrongVersion,
            LiteRtStatus::kLiteRtStatusErrorUnsupportedCompilerVersion => Error::WrongVersion,
            LiteRtStatus::kLiteRtStatusErrorIncompatibleByteCodeVersion => Error::WrongVersion,
            other => Error::Other(other, shim::status_string(other)),
        }
    }
}

/// 检查 LiteRT 状态码，成功返回 `Ok(())`。
///
/// 这是本 crate 所有 FFI 调用的统一"咽喉"：失败时先输出一条英文 `warn` 日志
/// （含状态码数值、C 侧符号名与 Rust 调用点位置），再返回映射后的 [`Error`]。
///
/// `#[track_caller]` 使 [`Location::caller`] 返回真正的调用方位置而非本函数，
/// 因此日志中的 `file:line` 直接指向发起 C 调用的绑定层代码，无需开启
/// debug 级别即可在 Logcat 中定位问题入口。
///
/// 注意：状态码 → 错误类型的映射发生在 [`Error::from_status`]，本函数只负责
/// 判定成败与打日志，保证日志行为可预测（每个失败的 C 调用恰好一条 warn）。
///
/// [Location::caller]: std::panic::Location::caller
#[inline]
#[track_caller]
pub(crate) fn check(status: i32) -> Result<()> {
    use crate::ffi::bindings::LiteRtStatus;
    if status == LiteRtStatus::kLiteRtStatusOk {
        Ok(())
    } else {
        let caller = std::panic::Location::caller();
        log::warn!(
            "LiteRT call failed at {}:{}:{}: status={} ({})",
            caller.file(),
            caller.line(),
            caller.column(),
            status,
            shim::status_string(status),
        );
        Err(Error::from_status(status))
    }
}

/// 检查空指针，非空则原样返回。
///
/// LiteRT 部分创建类 API（如 `LiteRtCreateEnvironment`）在失败时可能不写
/// 输出参数、保持其为 NULL，且状态码粒度较粗；此辅助函数用于把"拿到了 NULL
/// 句柄"这一异常情况显式化为 [`Error::NullPointer`]，避免空句柄流入后续
/// FFI 调用造成难以定位的段错误。
///
/// 失败时输出英文 `warn` 日志，`what` 参数用于标注是哪一类句柄为空
/// （如 `"LiteRtEnvironment"`）。
#[inline]
#[track_caller]
pub(crate) fn non_null<T>(ptr: *mut T, what: &'static str) -> Result<*mut T> {
    if ptr.is_null() {
        let caller = std::panic::Location::caller();
        log::warn!(
            "LiteRT returned null pointer for {} at {}:{}:{}",
            what,
            caller.file(),
            caller.line(),
            caller.column(),
        );
        Err(Error::NullPointer(what))
    } else {
        Ok(ptr)
    }
}
