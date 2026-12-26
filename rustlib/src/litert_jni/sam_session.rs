//! SAM 2.1 双模型会话的 JNI 桥（仅 Android 编译）。
//!
//! 为 Kotlin 侧提供 `SamHandle` 对应的 4 个 JNI 入口：
//! - `nativeSamCreate`：加载并编译编码器 / 解码器，创建会话句柄；
//! - `nativeSamEncode`：对整图执行一次编码器推理（每图一次）；
//! - `nativeSamDecode`：对单次点击执行解码器推理并返回二值掩码（每次点击）；
//! - `nativeSamClose`：释放会话。
//!
//! 数据边界约定（见 SPEC 能力 C）：
//! - 大张量一律不跨 JNI：原图以 RGB888 文件路径传入，Rust 侧完成
//!   ImageNet 归一化 + NCHW 排布；约 88MB 特征图全程 native 常驻；
//! - 跨 JNI 仅传递路径、`jfloat` 坐标与 256×256 二值掩码 `jfloatArray`；
//! - 创建时对双模型形状做 fail-fast 校验，不匹配立即失败；
//! - 错误模型：create 失败返回 0 句柄，encode / decode 失败返回 -1，
//!   底层错误文本不跨 JNI，由 Kotlin 侧按阶段映射文案；
//! - 所有运行时日志使用英文（见 AGENTS.md）。

use std::path::Path;
use std::time::Instant;

use jni::errors::{Error as JniError, ThrowRuntimeExAndDefault};
use jni::objects::{JClass, JString};
use jni::sys::{jfloat, jint, jlong};
use jni::EnvUnowned;
use litert_android::accelerator::Hardware;
use litert_android::compiled_model::CompiledModel;
use litert_android::environment::Environment;
use litert_android::options::{GpuPrecision, Options};
use litert_android::tensor_buffer::{TensorBuffer, TensorBufferType};
use litert_android::types::{ElementType, Model, SignatureIndex};

use crate::sam_math::{self, PromptConsts};

use super::init_logger;

/// 编码器输入元素数：`[1,3,1024,1024]`。
const ENCODER_INPUT_ELEMS: usize = 3 * 1024 * 1024;

/// 解码器特征输入（image_embeddings / feat_s1 / feat_s0）数量。
const FEATURE_INPUT_COUNT: usize = 3;

/// 解码器输入总数（3 个特征 + 1 个 sparse_prompt）。
const DECODER_INPUT_COUNT: usize = FEATURE_INPUT_COUNT + 1;

/// sparse_prompt 元素数：`[1,2,256]`。
const SPARSE_ELEMS: usize = 2 * 256;

/// 候选掩码 logits 元素数：`[1,3,256,256]`。
const MASK_ELEMS: usize = 3 * 256 * 256;

/// 输出二值掩码元素数：`[256,256]`。
const MASK_OUT_ELEMS: usize = 256 * 256;

/// 把 LiteRT 绑定错误映射为 JNI 错误（与 bridge.rs 同款语义）。
fn lerr(e: litert_android::error::Error) -> JniError {
    log::error!("LiteRT error: {e:?}");
    JniError::NullPtr("litert operation failed, see native log")
}

/// 把文件 IO 错误映射为 JNI 错误并记录英文日志。
fn io_err(context: &str, e: std::io::Error) -> JniError {
    log::error!("io failure ({context}): {e}");
    JniError::NullPtr("io failure")
}

/// 把 `jlong` 还原为 `&mut SamSession`。
///
/// # Safety
///
/// `handle` 必须来自 `nativeSamCreate` 且尚未被 `nativeSamClose` 释放；
/// 调用方（ViewModel）保证同一会话不存在并发 JNI 调用。
unsafe fn sam_session_from(handle: jlong) -> Option<&'static mut SamSession> {
    if handle == 0 {
        return None;
    }
    unsafe { (handle as *mut SamSession).as_mut() }
}

/// 临时浅拷贝若干会话缓冲区，组装成 `run` 所需的连续切片。
///
/// # Safety
///
/// - 返回元素与其来源共享同一 LiteRT 句柄；`TensorBuffer::drop` 会销毁
///   句柄，因此调用方在推理结束后必须对整个返回 Vec 调用
///   [`std::mem::forget`]，绝不允许正常 drop（否则句柄被销毁两次）；
/// - 借用期间来源缓冲区必须保持存活（由 `SamSession` 所有权保证），
///   且不得有其他并发访问（JNI 入口由 ViewModel 串行调用）。
unsafe fn shallow_copies(buffers: &[&TensorBuffer<'static>]) -> Vec<TensorBuffer<'static>> {
    buffers
        .iter()
        .map(|b| unsafe { std::ptr::read(*b) })
        .collect()
}

/// SAM 2.1 会话：双模型 + 常驻张量缓冲，所有权归本结构体。
///
/// 字段按 drop 顺序声明：张量缓冲最先释放，运行时环境最后释放，
/// 保证任何缓冲区销毁时环境仍然存活。
struct SamSession {
    /// 解码器输入顺序的 4 个缓冲区：3 个特征图（内容由编码器写入）
    /// + 1 个 sparse_prompt（下标 1，每次解码前重写）。
    dec_inputs: Vec<TensorBuffer<'static>>,
    /// 解码器输出顺序的缓冲区：pred_masks + iou_scores。
    dec_outputs: Vec<TensorBuffer<'static>>,
    /// 编码器输入 `[1,3,1024,1024]`（归一化 NCHW，整图一次写入）。
    input: TensorBuffer<'static>,
    /// 编码器输出下标 → `dec_inputs` 下标的映射（创建时按形状匹配）。
    enc_out_map: [usize; FEATURE_INPUT_COUNT],
    /// `dec_outputs` 中 pred_masks 的下标。
    masks_idx: usize,
    /// `dec_outputs` 中 iou_scores 的下标。
    iou_idx: usize,
    /// 点提示编码常量（会话创建时从文件加载）。
    consts: PromptConsts,
    /// 是否已对当前图完成编码（未编码时 decode 拒绝执行）。
    encoded: bool,
    /// 掩码解码器（轻，每次点击推理一次）。
    decoder: CompiledModel,
    /// 图像编码器（重，每图推理一次）。
    encoder: CompiledModel,
    /// 以下三个字段编译后不再被读取，仅持有所有权以保证：
    /// 1. 模型与运行时环境比编译产物、张量缓冲区活得更久；
    /// 2. 环境最后释放（字段按声明顺序 drop）。
    _decoder_model: Model,
    _encoder_model: Model,
    _env: Environment,
}

/// 读取张量的维度列表（fail-fast 自省用）。
fn tensor_dims(model: &Model, output: bool, index: usize) -> Result<Vec<i64>, JniError> {
    let sig = model.signature(SignatureIndex::default()).map_err(lerr)?;
    let tensor = if output {
        sig.output_tensor_by_index(index).map_err(lerr)?
    } else {
        sig.input_tensor_by_index(index).map_err(lerr)?
    };
    let layout = tensor
        .tensor_type()
        .map_err(lerr)?
        .layout
        .ok_or_else(|| {
            log::error!("tensor layout missing (output={output}, index={index})");
            JniError::NullPtr("tensor layout missing")
        })?;
    Ok(layout.dimensions)
}

/// 读取张量的完整布局（创建缓冲区用）。
fn tensor_layout(
    model: &Model,
    output: bool,
    index: usize,
) -> Result<litert_android::types::Layout, JniError> {
    let sig = model.signature(SignatureIndex::default()).map_err(lerr)?;
    let tensor = if output {
        sig.output_tensor_by_index(index).map_err(lerr)?
    } else {
        sig.input_tensor_by_index(index).map_err(lerr)?
    };
    tensor
        .tensor_type()
        .map_err(lerr)?
        .layout
        .ok_or_else(|| {
            log::error!("tensor layout missing (output={output}, index={index})");
            JniError::NullPtr("tensor layout missing")
        })
}

/// 用托管内存新建 Float32 缓冲区。
///
/// # Safety
///
/// 返回类型放宽为 `'static` 依赖两点：`TensorBuffer` 仅包装 LiteRT 裸句柄
/// （生命周期参数只存在于 `PhantomData`，不构成真实借用）；缓冲区随后由
/// `SamSession` 持有，而该结构的字段声明顺序保证环境比缓冲区活得更久。
unsafe fn make_buffer(
    env: &Environment,
    layout: litert_android::types::Layout,
) -> Result<TensorBuffer<'static>, JniError> {
    let elems: usize = layout
        .dimensions
        .iter()
        .map(|&d| d as usize)
        .product();
    let buffer = TensorBuffer::new_managed(
        env,
        ElementType::Float32,
        layout,
        TensorBufferType::HostMemory,
        elems * 4,
    )
    .map_err(lerr)?;
    Ok(buffer)
}

impl SamSession {
    /// 创建会话：加载常量与双模型、按同一加速器编译、形状校验并分配缓冲区。
    fn create(
        encoder_path: &str,
        decoder_path: &str,
        const_path: &str,
        hw: Hardware,
    ) -> Result<Box<Self>, JniError> {
        let const_bytes = std::fs::read(const_path)
            .map_err(|e| io_err("read prompt const file", e))?;
        let consts = PromptConsts::from_le_bytes(&const_bytes).ok_or_else(|| {
            log::error!("invalid prompt const file: expected {} floats", sam_math::CONST_FLOAT_COUNT);
            JniError::NullPtr("invalid prompt const file")
        })?;

        let env = Environment::build_default().map_err(lerr)?;
        let mut encoder_model =
            Model::from_file(&env, Path::new(encoder_path)).map_err(lerr)?;
        let mut decoder_model =
            Model::from_file(&env, Path::new(decoder_path)).map_err(lerr)?;

        // GPU 编译强制 FP32 精度（与现有会话一致，保证数值可对照）。
        let mut options = Options::create_with_accelerator(hw).map_err(lerr)?;
        if hw == Hardware::GPU {
            options
                .set_gpu_precision(GpuPrecision::Fp32)
                .map_err(lerr)?;
            log::info!("SAM compile with GPU FP32 precision");
        }
        let encoder = CompiledModel::create(&env, &mut encoder_model, &options).map_err(lerr)?;
        let decoder = CompiledModel::create(&env, &mut decoder_model, &options).map_err(lerr)?;

        // ---- fail-fast 形状校验 ----
        let enc_in = tensor_dims(&encoder_model, false, 0)?;
        if enc_in != vec![1, 3, 1024, 1024] {
            log::error!("unexpected encoder input shape: {enc_in:?}, want [1,3,1024,1024]");
            return Err(JniError::NullPtr("encoder input shape mismatch"));
        }
        // 解码器必须有 4 个输入（3 个特征 + 1 个 sparse_prompt）与 2 个输出。
        let dec_sig = decoder_model
            .signature(SignatureIndex::default())
            .map_err(lerr)?;
        if dec_sig.num_inputs().map_err(lerr)? != DECODER_INPUT_COUNT {
            log::error!("decoder must have {DECODER_INPUT_COUNT} inputs");
            return Err(JniError::NullPtr("decoder input count mismatch"));
        }
        if dec_sig.num_outputs().map_err(lerr)? != 2 {
            log::error!("decoder must have 2 outputs");
            return Err(JniError::NullPtr("decoder output count mismatch"));
        }
        let dec_in_dims: Vec<Vec<i64>> = (0..DECODER_INPUT_COUNT)
            .map(|i| tensor_dims(&decoder_model, false, i))
            .collect::<Result<_, _>>()?;
        let enc_out_dims: Vec<Vec<i64>> = (0..FEATURE_INPUT_COUNT)
            .map(|i| tensor_dims(&encoder_model, true, i))
            .collect::<Result<_, _>>()?;
        let dec_out_dims: Vec<Vec<i64>> = (0..2)
            .map(|i| tensor_dims(&decoder_model, true, i))
            .collect::<Result<_, _>>()?;

        // 解码器输入中恰有一个 sparse_prompt [1,2,256]，其余与编码器
        // 三个输出按形状一一对应。
        let mut enc_out_map: [usize; FEATURE_INPUT_COUNT] = [usize::MAX; FEATURE_INPUT_COUNT];
        let mut sparse_idx = usize::MAX;
        for (i, dims) in dec_in_dims.iter().enumerate() {
            if *dims == vec![1, 2, 256] {
                if sparse_idx != usize::MAX {
                    log::error!("multiple sparse_prompt inputs in decoder signature");
                    return Err(JniError::NullPtr("duplicate sparse input"));
                }
                sparse_idx = i;
                continue;
            }
            let matches: Vec<usize> = enc_out_dims
                .iter()
                .enumerate()
                .filter(|(_, d)| *d == dims)
                .map(|(j, _)| j)
                .collect();
            // 槽位占用检查：enc_out_map[enc_idx] 已非 MAX 说明该编码器输出已被绑定。
            if matches.len() != 1 || enc_out_map[matches[0]] != usize::MAX {
                log::error!(
                    "decoder input {i} shape {dims:?} does not match exactly one encoder output"
                );
                return Err(JniError::NullPtr("feature shape mismatch"));
            }
            enc_out_map[matches[0]] = i;
        }
        if sparse_idx != 1 {
            log::error!(
                "sparse_prompt input must be decoder input index 1, got {sparse_idx}"
            );
            return Err(JniError::NullPtr("sparse input position mismatch"));
        }
        if enc_out_map.iter().any(|&i| i == usize::MAX) {
            log::error!("encoder outputs not fully matched: map {enc_out_map:?}, outputs {enc_out_dims:?}");
            return Err(JniError::NullPtr("encoder output mapping incomplete"));
        }

        // 输出：pred_masks [1,3,256,256] 与 iou_scores [1,3] 按形状识别。
        let masks_out_idx = dec_out_dims
            .iter()
            .position(|d| *d == vec![1, 3, 256, 256])
            .ok_or_else(|| {
                log::error!("decoder outputs missing pred_masks: {dec_out_dims:?}");
                JniError::NullPtr("pred_masks missing")
            })?;
        let iou_out_idx = dec_out_dims.iter().position(|d| *d == vec![1, 3]).ok_or_else(|| {
            log::error!("decoder outputs missing iou_scores: {dec_out_dims:?}");
            JniError::NullPtr("iou_scores missing")
        })?;

        // ---- 分配常驻缓冲区 ----
        // SAFETY: 缓冲区由本会话持有，env 字段最后声明保证环境最后释放。
        let input = unsafe {
            make_buffer(&env, tensor_layout(&encoder_model, false, 0)?)?
        };
        let mut dec_inputs = Vec::with_capacity(DECODER_INPUT_COUNT);
        for i in 0..DECODER_INPUT_COUNT {
            dec_inputs.push(unsafe {
                make_buffer(&env, tensor_layout(&decoder_model, false, i)?)?
            });
        }
        let mut dec_outputs = Vec::with_capacity(2);
        for i in 0..2 {
            dec_outputs.push(unsafe {
                make_buffer(&env, tensor_layout(&decoder_model, true, i)?)?
            });
        }

        log::info!(
            "SAM session created (encoder inputs 1x3x1024x1024, decoder inputs {:?}, masks_idx {masks_out_idx}, iou_idx {iou_out_idx})",
            dec_in_dims
        );

        Ok(Box::new(Self {
            dec_inputs,
            dec_outputs,
            input,
            enc_out_map,
            masks_idx: masks_out_idx,
            iou_idx: iou_out_idx,
            consts,
            encoded: false,
            decoder,
            encoder,
            _decoder_model: decoder_model,
            _encoder_model: encoder_model,
            _env: env,
        }))
    }

    /// 对整图执行一次编码器推理；返回推理耗时（ms）。
    ///
    /// `rgb_path` 指向 1024×1024 RGB888 原始图像（HWC 行主序）。
    fn encode(&mut self, rgb_path: &str) -> Result<u64, JniError> {
        let bytes = std::fs::read(rgb_path)
            .map_err(|e| io_err("read rgb image", e))?;
        if bytes.len() != ENCODER_INPUT_ELEMS {
            log::error!(
                "rgb image size mismatch: {} bytes, want {}",
                bytes.len(),
                ENCODER_INPUT_ELEMS
            );
            return Err(JniError::NullPtr("rgb image size mismatch"));
        }
        let mut normalized = vec![0.0f32; ENCODER_INPUT_ELEMS];
        sam_math::normalize_rgb888_to_nchw(&bytes, 1024, 1024, &mut normalized);
        self.input.write_elements(&normalized).map_err(lerr)?;

        // 组装编码器输出切片（3 个特征缓冲区来自 dec_inputs 的非连续下标）。
        // SAFETY: run 结束后立即 forget，句柄不被销毁；详见 shallow_copies。
        let out_slice = unsafe {
            shallow_copies(&self
                .enc_out_map
                .iter()
                .map(|&i| &self.dec_inputs[i])
                .collect::<Vec<_>>())
        };
        let inputs = std::slice::from_ref(&self.input);
        let start = Instant::now();
        let result = self.encoder.run(0, inputs, &out_slice);
        let elapsed_ms = start.elapsed().as_millis() as u64;
        std::mem::forget(out_slice);
        result.map_err(lerr)?;
        self.encoded = true;
        log::info!("SAM encode completed in {elapsed_ms} ms");
        Ok(elapsed_ms)
    }

    /// 对单次点击执行解码器推理，输出 256×256 二值掩码（0.0 / 1.0）。
    ///
    /// `x` / `y` 为 1024 模型空间坐标；返回推理耗时（ms）。
    fn decode(&mut self, x: f32, y: f32, mask_out: &mut [f32]) -> Result<u64, JniError> {
        if !self.encoded {
            log::warn!("decode requested before encode");
            return Err(JniError::NullPtr("decode before encode"));
        }
        if mask_out.len() != MASK_OUT_ELEMS {
            return Err(JniError::NullPtr("mask output size mismatch"));
        }
        let mut sparse = vec![0.0f32; SPARSE_ELEMS];
        sam_math::encode_point(x, y, &self.consts, &mut sparse);
        self.dec_inputs[1].write_elements(&sparse).map_err(lerr)?;

        let start = Instant::now();
        let result = self.decoder.run(0, &self.dec_inputs, &self.dec_outputs);
        let elapsed_ms = start.elapsed().as_millis() as u64;
        result.map_err(lerr)?;

        let mut iou = [0.0f32; 3];
        self.dec_outputs[self.iou_idx]
            .read_elements(&mut iou)
            .map_err(lerr)?;
        let mut masks = vec![0.0f32; MASK_ELEMS];
        self.dec_outputs[self.masks_idx]
            .read_elements(&mut masks)
            .map_err(lerr)?;
        sam_math::select_and_threshold(&masks, &iou, mask_out);
        log::debug!(
            "SAM decode completed in {elapsed_ms} ms (iou {iou:?}, best {})",
            sam_math::argmax_iou(&iou)
        );
        Ok(elapsed_ms)
    }
}

/// 创建 SAM 会话，返回句柄（失败返回 0，不抛异常）。
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_litert_app_LiteRtNative_nativeSamCreate<
    'local,
    'other_local,
>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'other_local>,
    encoder_path: JString<'other_local>,
    decoder_path: JString<'other_local>,
    prompt_const_path: JString<'other_local>,
    accelerator: jni::sys::jint,
) -> jlong
where
    'local: 'other_local,
{
    unowned_env
        .with_env(|env| -> jni::errors::Result<_> {
            init_logger();
            let encoder_path = encoder_path.try_to_string(env)?;
            let decoder_path = decoder_path.try_to_string(env)?;
            let const_path = prompt_const_path.try_to_string(env)?;
            let hw = match accelerator {
                1 => Hardware::GPU,
                2 => Hardware::NPU,
                _ => Hardware::CPU,
            };
            match SamSession::create(&encoder_path, &decoder_path, &const_path, hw) {
                Ok(session) => Ok(Box::into_raw(session) as jlong),
                // 具体失败原因已在 create 内记录（log::error!），按约定返回 0。
                Err(_) => Ok(0),
            }
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

/// 对整图执行一次编码器推理，返回耗时 ms（失败返回 -1）。
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_litert_app_LiteRtNative_nativeSamEncode<
    'local,
    'other_local,
>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'other_local>,
    handle: jlong,
    rgb_path: JString<'other_local>,
) -> jint
where
    'local: 'other_local,
{
    unowned_env
        .with_env(|env| -> jni::errors::Result<_> {
            let session =
                unsafe { sam_session_from(handle) }.ok_or(JniError::NullPtr("session"))?;
            let rgb_path = rgb_path.try_to_string(env)?;
            match session.encode(&rgb_path) {
                Ok(ms) => Ok(ms as jint),
                Err(_) => Ok(-1),
            }
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

/// 对单次点击执行解码器推理，掩码写入 [mask_out]，返回耗时 ms（失败返回 -1）。
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_litert_app_LiteRtNative_nativeSamDecode<
    'local,
    'other_local,
>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'other_local>,
    handle: jlong,
    x: jfloat,
    y: jfloat,
    mask_out: jni::objects::JFloatArray<'other_local>,
) -> jint
where
    'local: 'other_local,
{
    unowned_env
        .with_env(|env| -> jni::errors::Result<_> {
            let session =
                unsafe { sam_session_from(handle) }.ok_or(JniError::NullPtr("session"))?;
            if mask_out.len(env)? != MASK_OUT_ELEMS {
                log::error!("mask output array size mismatch");
                return Ok(-1);
            }
            let mut mask = vec![0.0f32; MASK_OUT_ELEMS];
            let result = session.decode(x, y, &mut mask);
            match result {
                Ok(ms) => {
                    mask_out.set_region(env, 0, &mask)?;
                    Ok(ms as jint)
                }
                Err(_) => Ok(-1),
            }
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

/// 释放 SAM 会话句柄（幂等）。
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_litert_app_LiteRtNative_nativeSamClose<
    'local,
    'other_local,
>(
    _unowned_env: EnvUnowned<'local>,
    _class: JClass<'other_local>,
    handle: jlong,
) {
    if handle != 0 {
        // SAFETY: 句柄由 nativeSamCreate 创建且只释放一次（Kotlin 侧保证）。
        unsafe {
            drop(Box::from_raw(handle as *mut SamSession));
        }
    }
}
