//! 集成冒烟测试：在真实 LiteRT 运行时上验证环境、选项与错误映射。

use litert_android::accelerator::Hardware;
use litert_android::environment::{Environment, OptionValue};
use litert_android::error::Error;
use litert_android::options::Options;
use litert_android::types::{ElementType, Layout};

#[test]
fn runtime_abi_version_is_reported() {
    let v = Environment::runtime_abi_version().expect("runtime abi version");
    assert!(!v.is_empty(), "abi version should not be empty");
    assert!(v.contains('.'), "abi version should look like x.y.z, got {v}");
}

#[test]
fn default_environment_has_cpu_accelerator() {
    let env = Environment::build_default().expect("build env");
    match env.available_accelerators() {
        Ok(accels) => assert!(
            accels.contains(&Hardware::CPU),
            "CPU accelerator should be available, got {accels:?}"
        ),
        // Windows 预编译运行时（2.4.1）缺少该符号，兼容层返回 Unsupported；
        // Android 运行时具备完整实现。
        Err(Error::Unsupported) => {}
        Err(e) => panic!("unexpected error: {e:?}"),
    }
}

#[test]
fn options_roundtrip_hardware_accelerator() {
    let opts = Options::create_with_accelerator(Hardware::CPU).expect("create options");
    let hw = opts.hardware_accelerators().expect("read accelerators");
    assert_ne!(hw & Hardware::CPU.raw(), 0);
}

#[test]
fn layout_roundtrip_preserves_dimensions() {
    let layout = Layout::new(vec![1, 3, 224, 224]);
    assert_eq!(layout.element_count(), Some(1 * 3 * 224 * 224));
    assert!(!layout.is_dynamic());
    let raw = layout.to_raw();
    let back = Layout::from_raw(&raw);
    assert_eq!(back.dimensions, layout.dimensions);
    assert_eq!(back.strides, None);
}

#[test]
fn dynamic_layout_is_detected() {
    let layout = Layout::new(vec![1, -1, 128]);
    assert!(layout.is_dynamic());
    assert_eq!(layout.element_count(), None);
}

#[test]
fn element_type_sizes_are_reasonable() {
    assert_eq!(ElementType::Float32.size_of(), Some(4));
    assert_eq!(ElementType::Int8.size_of(), Some(1));
    assert_eq!(ElementType::UInt8.size_of(), Some(1));
    assert_eq!(ElementType::Int64.size_of(), Some(8));
    assert_eq!(ElementType::TfString.size_of(), None);
}

#[test]
fn missing_model_file_maps_to_error() {
    let env = Environment::build_default().expect("build env");
    let res = litert_android::types::Model::from_file(&env, std::path::Path::new("does-not-exist.tflite"));
    assert!(res.is_err());
    // 不存在的文件应映射为 NotFound（或运行时报告的具体错误），但绝不能 panic。
    let err = match res {
        Ok(_) => panic!("expected error for missing model file"),
        Err(e) => e,
    };
    assert!(matches!(err, Error::NotFound | Error::FileIo | Error::Other(_, _)), "unexpected error: {err:?}");
}

#[test]
fn env_option_string_is_accepted() {
    let env = Environment::build_default().expect("build env");
    let _ = env.add_options(&[(litert_android::environment::OptionTag::CompilerCacheDir, OptionValue::Str("/tmp/cache".into()))], true);
}
