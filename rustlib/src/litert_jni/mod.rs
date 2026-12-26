//! LiteRT 推理 JNI 子系统（app 壳，仅 Android 编译）。
//!
//! [`bridge`]：`com.litert.app.LiteRtNative` 的 JNI 入口
//! （模型编译 / 推理 / 签名查询，句柄以 `jlong` 形式跨 JNI 传递）。
//! [`sam_session`]：SAM 2.1 双模型会话（编码器 + 点提示解码器）。

#[cfg(target_os = "android")]
pub mod bridge;
#[cfg(target_os = "android")]
pub mod sam_session;

use log::LevelFilter;

/// 初始化 android_logger（幂等）。
///
/// 在首个 JNI 入口进入时调用，保证 Rust 侧日志经 `log` crate
/// 桥接到 Logcat；重复调用无副作用。
pub(crate) fn init_logger() {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(LevelFilter::Debug)
            .with_tag("LiteRtNative"),
    );
}
