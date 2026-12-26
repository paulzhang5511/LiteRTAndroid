//! LiteRT 2.5.0 C ABI 绑定层。
//!
//! - [`bindings`]：bindgen 生成的原始 FFI 声明。
//! - [`shim`]：运行时未导出、但头文件声明为 inline 的少量函数，用纯 Rust 等价实现。

pub mod bindings;
pub mod shim;
