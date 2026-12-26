//! LiteRT 推理 JNI 桥接层（app 壳，仅 Android 编译）。
//!
//! 为 Kotlin 侧（`com.litert.app.LiteRtNative`）提供模型加载、编译与推理
//! 入口。设计原则：
//! - 所有句柄以 `jlong` 形式在 Java 侧保存，由 Kotlin 显式 `close` 释放；
//! - JNI 层只做参数编组与错误转换，不承载业务逻辑；
//! - LiteRT 错误统一经 [`lerr`] 记录日志并映射为 JNI 错误，由
//!   `ThrowRuntimeExAndDefault` 策略转为 Java 异常 / 默认值，
//!   保证不会把 Rust panic 传播进 JVM；
//! - 所有运行时日志使用英文（见 AGENTS.md）。

use jni::errors::{Error as JniError, ThrowRuntimeExAndDefault};
use jni::objects::JClass;
use jni::sys::jlong;
use jni::EnvUnowned;
use litert_android::accelerator::Hardware;
use litert_android::compiled_model::CompiledModel;
use litert_android::environment::Environment;
use litert_android::options::{GpuPrecision, Options};
use litert_android::tensor_buffer::{TensorBuffer, TensorBufferType};
use litert_android::types::{ElementType, Model, SignatureIndex};

use super::init_logger;

/// 把 LiteRT 绑定错误映射为 JNI 错误。
///
/// 受孤儿规则限制无法实现 `From`，统一在本函数记录具体原因，
/// Kotlin 侧拿到的统一是 RuntimeException（附简要信息）。
fn lerr(e: litert_android::error::Error) -> JniError {
    log::error!("LiteRT error: {e:?}");
    JniError::NullPtr("litert operation failed, see native log")
}

/// 已编译模型会话：编译模型 + 所属环境 + 模型，保证生命周期正确。
struct NativeSession {
    env: Environment,
    model: Model,
    compiled: CompiledModel,
}

/// 把 `jlong` 还原为 `&NativeSession`。
///
/// # Safety
///
/// `handle` 必须来自 `nativeCompile*` 且尚未被 `nativeClose` 释放。
unsafe fn session_from(handle: jlong) -> Option<&'static NativeSession> {
    if handle == 0 {
        return None;
    }
    unsafe { (handle as *const NativeSession).as_ref() }
}

/// 把 JNI 层传入的加速器编号映射为 `Hardware`。
fn accelerator_from(raw: i32) -> Hardware {
    match raw {
        1 => Hardware::GPU,
        2 => Hardware::NPU,
        _ => Hardware::CPU,
    }
}

/// 创建会话并返回句柄（失败返回 0）。
///
/// GPU 编译强制使用 FP32 精度：默认 FP16 下部分模型数值
/// 偏差较大，验证场景需保持与 CPU 一致的数值精度。
fn build_session(env: Environment, mut model: Model, hw: Hardware) -> Result<jlong, JniError> {
    init_logger();
    let mut options = Options::create_with_accelerator(hw).map_err(lerr)?;
    if hw == Hardware::GPU {
        options
            .set_gpu_precision(GpuPrecision::Fp32)
            .map_err(lerr)?;
        log::info!("GPU compile with FP32 precision");
    }
    let compiled = CompiledModel::create(&env, &mut model, &options).map_err(lerr)?;
    let session = Box::new(NativeSession {
        env,
        model,
        compiled,
    });
    Ok(Box::into_raw(session) as jlong)
}

/// 返回 LiteRT 运行时 ABI 版本字符串。
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_litert_app_LiteRtNative_nativeVersion<
    'local,
    'other_local,
>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'other_local>,
) -> jni::sys::jstring
where
    'local: 'other_local,
{
    init_logger();
    unowned_env
        .with_env(|env| -> jni::errors::Result<_> {
            let v = Environment::runtime_abi_version().unwrap_or_else(|_| "unknown".into());
            let js = env.new_string(v)?;
            Ok(js.into_raw())
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

/// 用模型文件路径编译模型，返回会话句柄（失败抛异常，默认 0）。
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_litert_app_LiteRtNative_nativeCompileFile<
    'local,
    'other_local,
>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'other_local>,
    path: jni::objects::JString<'other_local>,
    accelerator: jni::sys::jint,
) -> jlong
where
    'local: 'other_local,
{
    unowned_env
        .with_env(|env| -> jni::errors::Result<_> {
            let path: String = path.try_to_string(env)?;
            let rt_env = Environment::build_default().map_err(lerr)?;
            let model =
                Model::from_file(&rt_env, std::path::Path::new(&path)).map_err(lerr)?;
            build_session(rt_env, model, accelerator_from(accelerator))
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

/// 用模型字节编译模型，返回会话句柄（失败抛异常，默认 0）。
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_litert_app_LiteRtNative_nativeCompileBytes<
    'local,
    'other_local,
>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'other_local>,
    bytes: jni::objects::JByteArray<'other_local>,
    accelerator: jni::sys::jint,
) -> jlong
where
    'local: 'other_local,
{
    unowned_env
        .with_env(|env| -> jni::errors::Result<_> {
            let raw: Vec<u8> = env.convert_byte_array(&bytes)?;
            let rt_env = Environment::build_default().map_err(lerr)?;
            let model = Model::from_bytes(&rt_env, &raw).map_err(lerr)?;
            build_session(rt_env, model, accelerator_from(accelerator))
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

/// 释放会话句柄。
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_litert_app_LiteRtNative_nativeClose<
    'local,
    'other_local,
>(
    _unowned_env: EnvUnowned<'local>,
    _class: JClass<'other_local>,
    handle: jlong,
) {
    if handle != 0 {
        // SAFETY: 句柄由 nativeCompile* 创建且只释放一次（Kotlin 侧保证）。
        unsafe {
            drop(Box::from_raw(handle as *mut NativeSession));
        }
    }
}

/// 返回模型的签名数量（失败抛异常，默认 0）。
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_litert_app_LiteRtNative_nativeSignatureCount<
    'local,
    'other_local,
>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'other_local>,
    handle: jlong,
) -> jni::sys::jint {
    unowned_env
        .with_env(|_env| -> jni::errors::Result<_> {
            let s = unsafe { session_from(handle) }.ok_or(JniError::NullPtr("session"))?;
            Ok(s.model.num_signatures().map_err(lerr)? as jni::sys::jint)
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

/// 返回默认签名第 `index` 个输入的名称。
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_litert_app_LiteRtNative_nativeInputName<
    'local,
    'other_local,
>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'other_local>,
    handle: jlong,
    index: jni::sys::jint,
) -> jni::sys::jstring {
    unowned_env
        .with_env(|env| -> jni::errors::Result<_> {
            let s = unsafe { session_from(handle) }.ok_or(JniError::NullPtr("session"))?;
            let name = s
                .model
                .signature(SignatureIndex::default())
                .and_then(|sig| sig.input_name(index as usize))
                .map_err(lerr)?;
            let js = env.new_string(name)?;
            Ok(js.into_raw())
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

/// 返回默认签名第 `index` 个输出的名称。
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_litert_app_LiteRtNative_nativeOutputName<
    'local,
    'other_local,
>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'other_local>,
    handle: jlong,
    index: jni::sys::jint,
) -> jni::sys::jstring {
    unowned_env
        .with_env(|env| -> jni::errors::Result<_> {
            let s = unsafe { session_from(handle) }.ok_or(JniError::NullPtr("session"))?;
            let name = s
                .model
                .signature(SignatureIndex::default())
                .and_then(|sig| sig.output_name(index as usize))
                .map_err(lerr)?;
            let js = env.new_string(name)?;
            Ok(js.into_raw())
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

/// 执行一次推理：拷贝输入、运行、拷贝输出。返回 `true` 表示成功。
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_litert_app_LiteRtNative_nativeRun<
    'local,
    'other_local,
>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'other_local>,
    handle: jlong,
    input: jni::objects::JFloatArray<'other_local>,
    output: jni::objects::JFloatArray<'other_local>,
) -> bool {
    unowned_env
        .with_env(|env| -> jni::errors::Result<_> {
            let session = unsafe { session_from(handle) }.ok_or(JniError::NullPtr("session"))?;
            let in_len = input.len(env)? as usize;
            let out_len = output.len(env)? as usize;
            let mut in_buf = vec![0.0f32; in_len];
            input.get_region(env, 0, &mut in_buf)?;

            let sig = session
                .model
                .signature(SignatureIndex::default())
                .map_err(lerr)?;
            let in_tensor = sig.input_tensor_by_index(0).map_err(lerr)?;
            let in_layout = in_tensor
                .tensor_type()
                .map_err(lerr)?
                .layout
                .ok_or(JniError::NullPtr("input layout"))?;
            let in_buffer = TensorBuffer::new_managed(
                &session.env,
                ElementType::Float32,
                in_layout,
                TensorBufferType::HostMemory,
                in_buf.len() * 4,
            )
            .map_err(lerr)?;
            in_buffer.write_elements(&in_buf).map_err(lerr)?;

            // 绑定签名中的全部输出（部分模型有多个输出，必须全部提供）。
            let out_count = sig.num_outputs().map_err(lerr)?;
            let mut bufs: Vec<TensorBuffer> = Vec::with_capacity(out_count);
            let mut out_elems: Vec<usize> = Vec::with_capacity(out_count);
            let mut offset = 0usize;
            for idx in 0..out_count {
                let t = sig.output_tensor_by_index(idx).map_err(lerr)?;
                let layout = t
                    .tensor_type()
                    .map_err(lerr)?
                    .layout
                    .ok_or(JniError::NullPtr("output layout"))?;
                let elems: usize = layout.dimensions.iter().map(|&d| d as usize).product();
                if offset + elems > out_len {
                    return Err(JniError::NullPtr("output array too small"));
                }
                offset += elems;
                bufs.push(
                    TensorBuffer::new_managed(
                        &session.env,
                        ElementType::Float32,
                        layout,
                        TensorBufferType::HostMemory,
                        elems * 4,
                    )
                    .map_err(lerr)?,
                );
                out_elems.push(elems);
            }

            let inputs = [in_buffer];
            session.compiled.run(0, &inputs, &bufs).map_err(lerr)?;

            // 依次把每个输出的元素拷回 Java 数组。
            let mut out_buf = vec![0.0f32; out_len];
            let mut pos = 0usize;
            for (i, elems) in out_elems.iter().enumerate() {
                bufs[i]
                    .read_elements(&mut out_buf[pos..pos + elems])
                    .map_err(lerr)?;
                pos += elems;
            }
            output.set_region(env, 0, &out_buf)?;
            Ok(true)
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}
