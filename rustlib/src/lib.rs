//! LiteRT Android 验证库：LiteRT 运行时的安全 Rust 绑定与 JNI 桥。
//!
//! 模块分层：
//! - `sam_math`：SAM 2.1 推理管线的纯数学层（平台无关，桌面可 `cargo test`）；
//! - `litert_jni`：`com.litert.app.LiteRtNative` 的 JNI 入口
//!   （模型编译 / 推理 / 签名查询 / SAM 双模型会话，仅 Android 编译）。
//!
//! 日志规范：运行时日志文案使用英文；注释使用简体中文。

pub mod sam_math;
#[cfg(target_os = "android")]
pub mod litert_jni;

/// 版本号。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    /// 版本号非空（仅冒烟测试用）。
    #[test]
    fn version_is_exposed() {
        assert!(!VERSION.is_empty());
    }
}
