//! 构建脚本：定位并链接 LiteRT 预编译原生库（仅 Android）。
//!
//! 策略：
//! 1. 优先使用环境变量 `LITERT_LIB_DIR` 指定的目录；
//! 2. 否则使用仓库开发布局下的 `prebuilt/<abi>` 目录。
//!
//! 目标 ABI 仅支持 Android（arm64-v8a / x86_64），其它平台直接报错，
//! 保证 crate 的 Android-only 定位清晰（见 Cargo.toml 与 README）。
//!
//! docs.rs 沙箱中没有 Android 目标与原生库（构建时设置 `DOCS_RS` 环境
//! 变量，见官方说明），此时跳过链接，仅生成文档。

use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=LITERT_LIB_DIR");

    // docs.rs 环境：无 Android 工具链，也没有 LiteRT 原生库可链接；
    // 直接返回以生成纯文档（`links = "LiteRt"` 元数据仍会照常记录）。
    if env::var_os("DOCS_RS").is_some() {
        return;
    }


    let target = env::var("TARGET").unwrap_or_default();
    let abi = abi_for_target(&target)
        .unwrap_or_else(|| {
            panic!(
                "litert-android only supports Android targets (arm64-v8a / x86_64), \
                 current target: {target}. To link LiteRT on other platforms, set \
                 LITERT_LIB_DIR and provide prebuilt libraries manually."
            );
        });

    let lib_dir = match env::var_os("LITERT_LIB_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => {
            let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
            manifest_dir.join("prebuilt").join(abi)
        }
    };

    if !lib_dir.exists() {
        panic!(
            "LiteRT native library directory not found ({}).\n\
             The crate's bundled prebuilt directory is missing, or specify another \
             path via the LITERT_LIB_DIR environment variable.",
            lib_dir.display()
        );
    }

    let lib_dir = lib_dir.canonicalize().unwrap_or(lib_dir);
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=dylib=LiteRt");

    // Android 链接期不需要额外系统库（libc/liblog/libEGL/libGLESv3 由系统提供，
    // 且在 app 打包 jniLibs 后由运行时动态加载）。
}

/// 把 Rust target triple 映射为 crate 内 prebuilt 子目录名；非 Android 返回 None。
fn abi_for_target(target: &str) -> Option<&'static str> {
    if target.starts_with("aarch64-linux-android") {
        Some("android_arm64")
    } else if target.starts_with("x86_64-linux-android") {
        Some("android_x86_64")
    } else {
        None
    }
}
