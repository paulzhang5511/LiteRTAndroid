//! 基础类型与安全封装：模型、子图、签名、张量、算子。
//!
//! 所有 LiteRT 句柄在本模块中被包装为 Rust 类型：
//! - [`Model`] 拥有底层 `LiteRtModel`，`Drop` 时释放；
//! - [`Subgraph`] / [`Signature`] / [`Tensor`] / [`Op`] 只是借用 [`Model`] 的视图，
//!   通过生命周期 `'m` 约束，避免悬垂。

use crate::error::{check, non_null, Error, Result};
use crate::ffi::bindings;
use crate::ffi::shim;
use core::ffi::c_char;
use core::marker::PhantomData;
use core::ptr;
use log::{debug, info, warn};

/// 张量元素类型（数据类型）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ElementType {
    /// 未指定。
    None = 0,
    /// 32 位浮点。
    Float32 = 1,
    /// 32 位有符号整数。
    Int32 = 2,
    /// 8 位无符号整数。
    UInt8 = 3,
    /// 64 位有符号整数。
    Int64 = 4,
    /// TensorFlow 字符串。
    TfString = 5,
    /// 布尔。
    Bool = 6,
    /// 16 位有符号整数。
    Int16 = 7,
    /// 64 位复数。
    Complex64 = 8,
    /// 8 位有符号整数。
    Int8 = 9,
    /// 16 位半精度浮点。
    Float16 = 10,
    /// 64 位浮点。
    Float64 = 11,
    /// 128 位复数。
    Complex128 = 12,
    /// 64 位无符号整数。
    UInt64 = 13,
    /// TensorFlow 资源句柄。
    TfResource = 14,
    /// TensorFlow 变体。
    TfVariant = 15,
    /// 32 位无符号整数。
    UInt32 = 16,
    /// 16 位无符号整数。
    UInt16 = 17,
    /// 4 位有符号整数。
    Int4 = 18,
    /// 16 位脑浮点。
    BFloat16 = 19,
    /// 2 位有符号整数。
    Int2 = 20,
    /// 4 位无符号整数。
    UInt4 = 21,
    /// FP8 E4M3FN。
    Float8E4M3FN = 22,
    /// FP8 E5M2。
    Float8E5M2 = 23,
}
impl ElementType {
    /// 由 C ABI 原始整数构造。
    pub fn from_raw(raw: i32) -> Option<Self> {
        Some(match raw {
            0 => ElementType::None,
            1 => ElementType::Float32,
            2 => ElementType::Int32,
            3 => ElementType::UInt8,
            4 => ElementType::Int64,
            5 => ElementType::TfString,
            6 => ElementType::Bool,
            7 => ElementType::Int16,
            8 => ElementType::Complex64,
            9 => ElementType::Int8,
            10 => ElementType::Float16,
            11 => ElementType::Float64,
            12 => ElementType::Complex128,
            13 => ElementType::TfResource,
            14 => ElementType::TfVariant,
            16 => ElementType::UInt32,
            17 => ElementType::UInt16,
            18 => ElementType::Int4,
            19 => ElementType::BFloat16,
            20 => ElementType::Int2,
            21 => ElementType::UInt4,
            22 => ElementType::Float8E4M3FN,
            23 => ElementType::Float8E5M2,
            _ => return None,
        })
    }

    /// 转换为 C ABI 原始整数。
    pub const fn as_raw(self) -> i32 {
        self as i32
    }

    /// 单个元素的字节大小（未知类型返回 `None`）。
    pub const fn size_of(self) -> Option<usize> {
        Some(match self {
            ElementType::Int2 => 1,
            ElementType::Int4 | ElementType::UInt4 | ElementType::Float8E4M3FN
            | ElementType::Float8E5M2 => 1,
            ElementType::Int8 | ElementType::UInt8 | ElementType::Bool => 1,
            ElementType::Int16 | ElementType::UInt16 | ElementType::Float16
            | ElementType::BFloat16 => 2,
            ElementType::Int32 | ElementType::UInt32 | ElementType::Float32 => 4,
            ElementType::Int64 | ElementType::UInt64 | ElementType::Float64
            | ElementType::Complex64 => 8,
            ElementType::Complex128 => 16,
            ElementType::None | ElementType::TfString | ElementType::TfResource
            | ElementType::TfVariant => return None,
        })
    }
}

/// 张量布局：维度与可选步长。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Layout {
    /// 各维度大小；动态维度以负数表示。
    pub dimensions: Vec<i64>,
    /// 步长（可选），长度与 `dimensions` 一致。
    pub strides: Option<Vec<u32>>,
}

impl Layout {
    /// 构造无步长布局。
    pub fn new(dimensions: Vec<i64>) -> Self {
        Self { dimensions, strides: None }
    }

    /// 元素总数；含动态维度时返回 `None`。
    pub fn element_count(&self) -> Option<usize> {
        let mut n: usize = 1;
        for &d in &self.dimensions {
            if d < 0 {
                return None;
            }
            n = n.checked_mul(d as usize)?;
        }
        Some(n)
    }

    /// 是否为动态形状（任一维度 < 0）。
    pub fn is_dynamic(&self) -> bool {
        self.dimensions.iter().any(|&d| d < 0)
    }

    /// 由 C 结构体读取。
    /// 由 C 结构体读取（公开以便测试与互操作）。
    pub fn from_raw(raw: &bindings::LiteRtLayout) -> Self {
        let rank = (raw.rank() as usize).min(8);
        let dimensions = raw.dimensions[..rank].iter().map(|&d| d as i64).collect();
        let strides = if raw.has_strides() != 0 {
            Some(raw.strides[..rank].to_vec())
        } else {
            None
        };
        Self { dimensions, strides }
    }

    /// 转换为 C 结构体。
    /// 转换为 C 结构体（公开以便测试与互操作）。
    pub fn to_raw(&self) -> bindings::LiteRtLayout {
        // SAFETY: LiteRtLayout 是纯 POD 结构体（位域 + 定长数组），全零是合法初值。
        let mut layout: bindings::LiteRtLayout = unsafe { core::mem::zeroed() };
        let rank = self.dimensions.len().min(8);
        layout.set_rank(rank as u32);
        for (i, &d) in self.dimensions.iter().take(rank).enumerate() {
            layout.dimensions[i] = d as i32;
        }
        if let Some(s) = &self.strides {
            layout.set_has_strides(1);
            for (i, &v) in s.iter().take(rank).enumerate() {
                layout.strides[i] = v;
            }
        }
        layout
    }
}

/// 张量类型：元素类型 + 形状。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TensorType {
    /// 元素类型。
    pub element_type: ElementType,
    /// 布局；动态 rank 时为 `None`。
    pub layout: Option<Layout>,
}

/// 量化参数。
#[derive(Debug, Clone, PartialEq)]
pub enum Quantization {
    /// 无量化。
    None,
    /// 逐张量量化。
    PerTensor {
        /// 缩放因子。
        scale: f32,
        /// 零点。
        zero_point: i64,
    },
    /// 逐通道量化。
    PerChannel {
        /// 量化维度。
        quantized_dimension: i32,
        /// 各通道缩放因子。
        scales: Vec<f32>,
        /// 各通道零点。
        zero_points: Vec<i64>,
    },
    /// 分块量化（仅暴露块大小）。
    BlockWise {
        /// 块大小。
        block_size: i32,
    },
}

/// 子图索引。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SubgraphIndex(pub usize);

/// 签名索引。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SignatureIndex(pub usize);

impl SignatureIndex {
    /// 默认签名（索引 0）。
    pub const DEFAULT: Self = SignatureIndex(0);
}

/// 输入 / 输出下标。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InputOutputIndex(pub usize);

impl From<usize> for InputOutputIndex {
    fn from(v: usize) -> Self {
        InputOutputIndex(v)
    }
}

/// 模型句柄。拥有 `LiteRtModel`，`Drop` 时释放。
pub struct Model {
    raw: bindings::LiteRtModel,
    /// 从内存加载时保留的缓冲区，保证 LiteRT 不复制数据时仍有效。
    _owned: Option<Box<[u8]>>,
}

// SAFETY: `LiteRtModel` 由 LiteRT 运行时管理，Rust 侧只做不可变共享。
unsafe impl Send for Model {}
unsafe impl Sync for Model {}

impl Model {
    /// 从文件加载模型。
    ///
    /// 路径以 C 字符串传递给 LiteRT，由运行时自行打开并读取文件
    /// （跨 JNI 边界只传路径字符串，符合仓库 AGENTS.md 的边界约束）。
    /// 成功时输出 `info` 日志，便于确认 APK 内模型资产是否被正确加载。
    pub fn from_file(env: &crate::environment::Environment, path: &std::path::Path) -> Result<Self> {
        let c_path = path_to_cstring(path)?;
        let mut raw: bindings::LiteRtModel = ptr::null_mut();
        let status = unsafe {
            bindings::LiteRtCreateModelFromFile(env.raw(), c_path.as_ptr(), &mut raw)
        };
        check(status)?;
        let model = Self { raw: non_null(raw, "LiteRtModel")?, _owned: None };
        info!("model loaded from file: {}", path.display());
        Ok(model)
    }

    /// 从内存缓冲区加载模型（内部复制一份，保证生命周期安全）。
    pub fn from_bytes(env: &crate::environment::Environment, buffer: &[u8]) -> Result<Self> {
        Self::from_buffer(env, buffer)
    }

    /// 从内存缓冲区加载模型（内部复制一份，保证生命周期安全）。
    ///
    /// # 所有权说明
    /// LiteRT 不复制 buffer 数据，而是直接引用其地址；因此本方法先把
    /// 输入切片复制为堆分配的 `Box<[u8]>` 存入 `_owned` 字段，由 [`Model`]
    /// 自己保证底层字节在模型存续期间始终有效——这是 Rust 侧承担的
    /// 生命周期责任，C 侧不做任何保证。
    pub fn from_buffer(env: &crate::environment::Environment, buffer: &[u8]) -> Result<Self> {
        let owned: Box<[u8]> = buffer.into();
        let mut raw: bindings::LiteRtModel = ptr::null_mut();
        let status = unsafe {
            bindings::LiteRtCreateModelFromBuffer(
                env.raw(),
                owned.as_ptr() as *const _,
                owned.len(),
                &mut raw,
            )
        };
        check(status)?;
        let size = owned.len();
        let model = Self { raw: non_null(raw, "LiteRtModel")?, _owned: Some(owned) };
        info!("model loaded from buffer (size_bytes={})", size);
        Ok(model)
    }

    /// 从文件描述符区域加载模型（LiteRT 内部会复制 fd）。
    ///
    /// 适用于 APK 内模型已由 `AssetFileDescriptor` / `openFd` 打开的场景，
    /// 避免再走一遍文件系统路径。`offset`/`size` 定位模型在 fd 中的字节区间。
    pub fn from_fd(
        env: &crate::environment::Environment,
        fd: i32,
        offset: usize,
        size: usize,
    ) -> Result<Self> {
        let mut raw: bindings::LiteRtModel = ptr::null_mut();
        let status =
            unsafe { bindings::LiteRtCreateModelFromFd(env.raw(), fd, offset, size, &mut raw) };
        check(status)?;
        let model = Self { raw: non_null(raw, "LiteRtModel")?, _owned: None };
        info!("model loaded from fd (fd={}, offset={}, size_bytes={})", fd, offset, size);
        Ok(model)
    }

    /// 原始句柄。
    pub fn raw(&self) -> bindings::LiteRtModel {
        self.raw
    }

    /// 读取模型元数据。
    pub fn metadata(&self, key: &str) -> Result<Option<&[u8]>> {
        let c_key = str_to_cstring(key)?;
        let mut buf: *const core::ffi::c_void = ptr::null();
        let mut size: usize = 0;
        let status =
            unsafe { bindings::LiteRtGetModelMetadata(self.raw, c_key.as_ptr(), &mut buf, &mut size) };
        check(status)?;
        if buf.is_null() || size == 0 {
            return Ok(None);
        }
        Ok(Some(unsafe { core::slice::from_raw_parts(buf as *const u8, size) }))
    }

    /// 写入模型元数据（LiteRT 内部复制 key 与数据）。
    pub fn set_metadata(&mut self, key: &str, data: &[u8]) -> Result<()> {
        let c_key = str_to_cstring(key)?;
        let status = unsafe {
            bindings::LiteRtAddModelMetadata(
                self.raw,
                c_key.as_ptr(),
                data.as_ptr() as *const core::ffi::c_void,
                data.len(),
            )
        };
        check(status)
    }

    /// 主子图索引。
    pub fn main_subgraph_index(&self) -> Result<SubgraphIndex> {
        let mut idx: usize = 0;
        let status = unsafe { bindings::LiteRtGetMainModelSubgraphIndex(self.raw, &mut idx) };
        check(status)?;
        Ok(SubgraphIndex(idx))
    }

    /// 子图数量。
    pub fn num_subgraphs(&self) -> Result<usize> {
        let mut n: usize = 0;
        let status = unsafe { bindings::LiteRtGetNumModelSubgraphs(self.raw, &mut n) };
        check(status)?;
        Ok(n)
    }

    /// 获取指定索引的子图。
    pub fn subgraph(&self, index: SubgraphIndex) -> Result<Subgraph<'_>> {
        let mut raw: bindings::LiteRtSubgraph = ptr::null_mut();
        let status = unsafe { bindings::LiteRtGetModelSubgraph(self.raw, index.0, &mut raw) };
        check(status)?;
        Ok(Subgraph { raw: non_null(raw, "LiteRtSubgraph")?, _model: std::marker::PhantomData })
    }

    /// 签名数量。
    pub fn num_signatures(&self) -> Result<usize> {
        let mut n: usize = 0;
        let status = unsafe { bindings::LiteRtGetNumModelSignatures(self.raw, &mut n) };
        check(status)?;
        Ok(n)
    }

    /// 获取指定索引的签名。
    pub fn signature(&self, index: SignatureIndex) -> Result<Signature<'_>> {
        let mut raw: bindings::LiteRtSignature = ptr::null_mut();
        let status = unsafe { bindings::LiteRtGetModelSignature(self.raw, index.0, &mut raw) };
        check(status)?;
        Ok(Signature { raw: non_null(raw, "LiteRtSignature")?, _model: std::marker::PhantomData })
    }

    /// 按 key 查找签名。
    ///
    /// C ABI 未提供按 key 直接查找的接口，这里线性扫描所有签名比对 key。
    /// 找不到时返回 [`Error::NotFound`] 并输出 `warn` 日志。
    pub fn signature_by_key(&self, key: &str) -> Result<Signature<'_>> {
        let n = self.num_signatures()?;
        for i in 0..n {
            let sig = self.signature(SignatureIndex(i))?;
            if sig.key()? == key {
                return Ok(sig);
            }
        }
        warn!("signature not found: key={}", key);
        Err(Error::NotFound)
    }
}

impl Drop for Model {
    /// 析构模型。
    ///
    /// `_owned` 字段先于 `raw` 释放（字段声明顺序），随后销毁 C 侧句柄；
    /// 由于 LiteRT 已在析构时不再引用缓冲数据，该顺序是安全的。
    /// 以 `debug` 日志记录，用于排查"模型先于环境释放"问题。
    fn drop(&mut self) {
        if !self.raw.is_null() {
            debug!("destroying LiteRT model");
            unsafe { bindings::LiteRtDestroyModel(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}

/// 子图视图，借用自 [`Model`]。
pub struct Subgraph<'m> {
    raw: bindings::LiteRtSubgraph,
    _model: PhantomData<&'m Model>,
}

impl<'m> Subgraph<'m> {
    /// 原始句柄。
    pub fn raw(&self) -> bindings::LiteRtSubgraph {
        self.raw
    }

    /// 子图名称。
    pub fn name(&self) -> Result<String> {
        let mut ptr_name: *const c_char = ptr::null();
        let status = unsafe { bindings::LiteRtGetSubgraphName(self.raw, &mut ptr_name) };
        check(status)?;
        Ok(unsafe { shim::cstr_to_str(ptr_name) }.unwrap_or("").to_string())
    }

    /// 输入张量数量。
    pub fn num_inputs(&self) -> Result<usize> {
        let mut n: usize = 0;
        let status = unsafe { bindings::LiteRtGetNumSubgraphInputs(self.raw, &mut n) };
        check(status)?;
        Ok(n)
    }

    /// 第 `index` 个输入张量。
    pub fn input(&self, index: usize) -> Result<Tensor<'m>> {
        let mut raw: bindings::LiteRtTensor = ptr::null_mut();
        let status = unsafe { bindings::LiteRtGetSubgraphInput(self.raw, index, &mut raw) };
        check(status)?;
        Ok(Tensor { raw: non_null(raw, "LiteRtTensor")?, _model: std::marker::PhantomData })
    }

    /// 输出张量数量。
    pub fn num_outputs(&self) -> Result<usize> {
        let mut n: usize = 0;
        let status = unsafe { bindings::LiteRtGetNumSubgraphOutputs(self.raw, &mut n) };
        check(status)?;
        Ok(n)
    }

    /// 第 `index` 个输出张量。
    pub fn output(&self, index: usize) -> Result<Tensor<'m>> {
        let mut raw: bindings::LiteRtTensor = ptr::null_mut();
        let status = unsafe { bindings::LiteRtGetSubgraphOutput(self.raw, index, &mut raw) };
        check(status)?;
        Ok(Tensor { raw: non_null(raw, "LiteRtTensor")?, _model: std::marker::PhantomData })
    }

    /// 算子数量。
    pub fn num_ops(&self) -> Result<usize> {
        let mut n: usize = 0;
        let status = unsafe { bindings::LiteRtGetNumSubgraphOps(self.raw, &mut n) };
        check(status)?;
        Ok(n)
    }

    /// 第 `index` 个算子。
    pub fn op(&self, index: usize) -> Result<Op<'m>> {
        let mut raw: bindings::LiteRtOp = ptr::null_mut();
        let status = unsafe { bindings::LiteRtGetSubgraphOp(self.raw, index, &mut raw) };
        check(status)?;
        Ok(Op { raw: non_null(raw, "LiteRtOp")?, _model: std::marker::PhantomData })
    }
}

/// 签名视图，借用自 [`Model`]。
pub struct Signature<'m> {
    raw: bindings::LiteRtSignature,
    _model: PhantomData<&'m Model>,
}

impl<'m> Signature<'m> {
    /// 原始句柄。
    pub fn raw(&self) -> bindings::LiteRtSignature {
        self.raw
    }

    /// 签名 key。
    pub fn key(&self) -> Result<String> {
        let mut ptr_key: *const c_char = ptr::null();
        let status = unsafe { bindings::LiteRtGetSignatureKey(self.raw, &mut ptr_key) };
        check(status)?;
        Ok(unsafe { shim::cstr_to_str(ptr_key) }.unwrap_or("").to_string())
    }

    /// 关联子图。
    pub fn subgraph(&self) -> Result<Subgraph<'m>> {
        let mut raw: bindings::LiteRtSubgraph = ptr::null_mut();
        let status = unsafe { bindings::LiteRtGetSignatureSubgraph(self.raw, &mut raw) };
        check(status)?;
        Ok(Subgraph { raw: non_null(raw, "LiteRtSubgraph")?, _model: std::marker::PhantomData })
    }

    /// 输入数量。
    pub fn num_inputs(&self) -> Result<usize> {
        let mut n: usize = 0;
        let status = unsafe { bindings::LiteRtGetNumSignatureInputs(self.raw, &mut n) };
        check(status)?;
        Ok(n)
    }

    /// 第 `index` 个输入张量名称。
    pub fn input_name(&self, index: usize) -> Result<String> {
        let mut ptr_name: *const c_char = ptr::null();
        let status =
            unsafe { bindings::LiteRtGetSignatureInputName(self.raw, index, &mut ptr_name) };
        check(status)?;
        Ok(unsafe { shim::cstr_to_str(ptr_name) }.unwrap_or("").to_string())
    }

    /// 按名称获取输入张量。
    pub fn input_tensor(&self, name: &str) -> Result<Tensor<'m>> {
        let c_name = str_to_cstring(name)?;
        let mut raw: bindings::LiteRtTensor = ptr::null_mut();
        let status =
            unsafe { bindings::LiteRtGetSignatureInputTensor(self.raw, c_name.as_ptr(), &mut raw) };
        check(status)?;
        Ok(Tensor { raw: non_null(raw, "LiteRtTensor")?, _model: std::marker::PhantomData })
    }

    /// 按索引获取输入张量。
    pub fn input_tensor_by_index(&self, index: usize) -> Result<Tensor<'m>> {
        let mut raw: bindings::LiteRtTensor = ptr::null_mut();
        let status = unsafe {
            bindings::LiteRtGetSignatureInputTensorByIndex(self.raw, index, &mut raw)
        };
        check(status)?;
        Ok(Tensor { raw: non_null(raw, "LiteRtTensor")?, _model: std::marker::PhantomData })
    }

    /// 输出数量。
    pub fn num_outputs(&self) -> Result<usize> {
        let mut n: usize = 0;
        let status = unsafe { bindings::LiteRtGetNumSignatureOutputs(self.raw, &mut n) };
        check(status)?;
        Ok(n)
    }

    /// 第 `index` 个输出张量名称。
    pub fn output_name(&self, index: usize) -> Result<String> {
        let mut ptr_name: *const c_char = ptr::null();
        let status =
            unsafe { bindings::LiteRtGetSignatureOutputName(self.raw, index, &mut ptr_name) };
        check(status)?;
        Ok(unsafe { shim::cstr_to_str(ptr_name) }.unwrap_or("").to_string())
    }

    /// 按名称获取输出张量。
    pub fn output_tensor(&self, name: &str) -> Result<Tensor<'m>> {
        let c_name = str_to_cstring(name)?;
        let mut raw: bindings::LiteRtTensor = ptr::null_mut();
        let status = unsafe {
            bindings::LiteRtGetSignatureOutputTensor(self.raw, c_name.as_ptr(), &mut raw)
        };
        check(status)?;
        Ok(Tensor { raw: non_null(raw, "LiteRtTensor")?, _model: std::marker::PhantomData })
    }

    /// 按索引获取输出张量。
    pub fn output_tensor_by_index(&self, index: usize) -> Result<Tensor<'m>> {
        let mut raw: bindings::LiteRtTensor = ptr::null_mut();
        let status = unsafe {
            bindings::LiteRtGetSignatureOutputTensorByIndex(self.raw, index, &mut raw)
        };
        check(status)?;
        Ok(Tensor { raw: non_null(raw, "LiteRtTensor")?, _model: std::marker::PhantomData })
    }
}

/// 张量视图，借用自 [`Model`]。
pub struct Tensor<'m> {
    raw: bindings::LiteRtTensor,
    _model: PhantomData<&'m Model>,
}

impl<'m> Tensor<'m> {
    /// 原始句柄。
    pub fn raw(&self) -> bindings::LiteRtTensor {
        self.raw
    }

    /// 张量名称。
    pub fn name(&self) -> Result<String> {
        let mut ptr_name: *const c_char = ptr::null();
        let status = unsafe { bindings::LiteRtGetTensorName(self.raw, &mut ptr_name) };
        check(status)?;
        Ok(unsafe { shim::cstr_to_str(ptr_name) }.unwrap_or("").to_string())
    }

    /// 张量索引。
    pub fn index(&self) -> Result<u32> {
        let mut idx: u32 = 0;
        let status = unsafe { bindings::LiteRtGetTensorIndex(self.raw, &mut idx) };
        check(status)?;
        Ok(idx)
    }

    /// 张量类型（元素类型 + 布局）。
    pub fn tensor_type(&self) -> Result<TensorType> {
        let mut type_id: bindings::LiteRtTensorTypeId::Type = 0;
        let status = unsafe { bindings::LiteRtGetTensorTypeId(self.raw, &mut type_id) };
        check(status)?;
        if type_id == bindings::LiteRtTensorTypeId::kLiteRtRankedTensorType {
            let mut ranked = bindings::LiteRtRankedTensorType::default();
            let status = unsafe { bindings::LiteRtGetRankedTensorType(self.raw, &mut ranked) };
            check(status)?;
            Ok(TensorType {
                element_type: ElementType::from_raw(ranked.element_type)
                    .ok_or(Error::Other(ranked.element_type, "unknown element type"))?,
                layout: Some(Layout::from_raw(&ranked.layout)),
            })
        } else {
            let mut unranked = bindings::LiteRtUnrankedTensorType::default();
            let status = unsafe { bindings::LiteRtGetUnrankedTensorType(self.raw, &mut unranked) };
            check(status)?;
            Ok(TensorType {
                element_type: ElementType::from_raw(unranked.element_type)
                    .ok_or(Error::Other(unranked.element_type, "unknown element type"))?,
                layout: None,
            })
        }
    }

    /// 元素类型。
    pub fn element_type(&self) -> Result<ElementType> {
        Ok(self.tensor_type()?.element_type)
    }

    /// 量化参数。
    pub fn quantization(&self) -> Result<Quantization> {
        let mut q_type: bindings::LiteRtQuantizationTypeId::Type = 0;
        let status = unsafe { bindings::LiteRtGetQuantizationTypeId(self.raw, &mut q_type) };
        check(status)?;
        match q_type {
            bindings::LiteRtQuantizationTypeId::kLiteRtQuantizationNone => Ok(Quantization::None),
            bindings::LiteRtQuantizationTypeId::kLiteRtQuantizationPerTensor => {
                let mut q = bindings::LiteRtQuantizationPerTensor::default();
                let status =
                    unsafe { bindings::LiteRtGetPerTensorQuantization(self.raw, &mut q) };
                check(status)?;
                Ok(Quantization::PerTensor { scale: q.scale, zero_point: q.zero_point })
            }
            bindings::LiteRtQuantizationTypeId::kLiteRtQuantizationPerChannel => {
                let mut q = bindings::LiteRtQuantizationPerChannel::default();
                let status =
                    unsafe { bindings::LiteRtGetPerChannelQuantization(self.raw, &mut q) };
                check(status)?;
                let n = q.num_channels as usize;
                let scales = if q.scales.is_null() {
                    Vec::new()
                } else {
                    unsafe { core::slice::from_raw_parts(q.scales, n) }.to_vec()
                };
                let zero_points = if q.zero_points.is_null() {
                    Vec::new()
                } else {
                    unsafe { core::slice::from_raw_parts(q.zero_points, n) }.to_vec()
                };
                Ok(Quantization::PerChannel {
                    quantized_dimension: q.quantized_dimension,
                    scales,
                    zero_points,
                })
            }
            bindings::LiteRtQuantizationTypeId::kLiteRtQuantizationBlockWise => {
                let mut q = bindings::LiteRtQuantizationBlockWise::default();
                let status =
                    unsafe { bindings::LiteRtGetBlockWiseQuantization(self.raw, &mut q) };
                check(status)?;
                Ok(Quantization::BlockWise { block_size: q.block_size })
            }
            other => Err(Error::Other(other, "unknown quantization type")),
        }
    }

    /// 若张量定义了常量权重，返回其字节数据。
    pub fn weights(&self) -> Result<Option<&[u8]>> {
        let mut weights: bindings::LiteRtWeights = ptr::null_mut();
        let status = unsafe { bindings::LiteRtGetTensorWeights(self.raw, &mut weights) };
        check(status)?;
        if weights.is_null() {
            return Ok(None);
        }
        let mut addr: *const core::ffi::c_void = ptr::null();
        let mut size: usize = 0;
        let status = unsafe { bindings::LiteRtGetWeightsBytes(weights, &mut addr, &mut size) };
        check(status)?;
        if addr.is_null() || size == 0 {
            return Ok(None);
        }
        Ok(Some(unsafe { core::slice::from_raw_parts(addr as *const u8, size) }))
    }

    /// 权重的 buffer id。
    pub fn weights_buffer_id(&self) -> Result<i32> {
        let mut weights: bindings::LiteRtWeights = ptr::null_mut();
        let status = unsafe { bindings::LiteRtGetTensorWeights(self.raw, &mut weights) };
        check(status)?;
        if weights.is_null() {
            return Ok(-1);
        }
        let mut id: i32 = 0;
        let status = unsafe { bindings::LiteRtGetWeightsBufferId(weights, &mut id) };
        check(status)?;
        Ok(id)
    }

    /// 引用该张量的算子数量。
    pub fn num_uses(&self) -> Result<usize> {
        let mut n: usize = 0;
        let status = unsafe { bindings::LiteRtGetNumTensorUses(self.raw, &mut n) };
        check(status)?;
        Ok(n)
    }

    /// 第 `index` 个使用该张量的算子及参数下标。
    pub fn use_at(&self, index: usize) -> Result<(Op<'m>, usize)> {
        let mut op: bindings::LiteRtOp = ptr::null_mut();
        let mut arg: usize = 0;
        let status =
            unsafe { bindings::LiteRtGetTensorUse(self.raw, index, &mut op, &mut arg) };
        check(status)?;
        Ok((Op { raw: non_null(op, "LiteRtOp")?, _model: std::marker::PhantomData }, arg))
    }

    /// 定义该张量的算子（子图输入返回 `None`）。
    pub fn defining_op(&self) -> Result<Option<Op<'m>>> {
        let mut has_defining_op = false;
        let mut defining = bindings::LiteRtTensorDefiningOp::default();
        let status = unsafe {
            bindings::LiteRtGetTensorDefiningOp(self.raw, &mut has_defining_op, &mut defining)
        };
        check(status)?;
        if !has_defining_op || defining.op.is_null() {
            Ok(None)
        } else {
            Ok(Some(Op { raw: defining.op, _model: std::marker::PhantomData }))
        }
    }

    /// 拥有该张量的子图；张量未挂载到已提交子图时返回 `None`。
    pub fn subgraph(&self) -> Result<Option<Subgraph<'m>>> {
        let mut raw: bindings::LiteRtSubgraph = ptr::null_mut();
        let status = unsafe { bindings::LiteRtGetTensorSubgraph(self.raw, &mut raw) };
        check(status)?;
        if raw.is_null() {
            Ok(None)
        } else {
            Ok(Some(Subgraph { raw, _model: PhantomData }))
        }
    }
}

/// 算子视图，借用自 [`Model`]。
pub struct Op<'m> {
    raw: bindings::LiteRtOp,
    _model: PhantomData<&'m Model>,
}

impl<'m> Op<'m> {
    /// 原始句柄。
    pub fn raw(&self) -> bindings::LiteRtOp {
        self.raw
    }

    /// 算子码。
    pub fn op_code(&self) -> Result<crate::op_code::OpCode> {
        let mut code: i32 = 0;
        let status = unsafe { bindings::LiteRtGetOpCode(self.raw, &mut code) };
        check(status)?;
        crate::op_code::OpCode::from_raw(code).ok_or(Error::Other(code, "unknown op code"))
    }

    /// 自定义算子码（内置算子返回 `None`）。
    pub fn custom_code(&self) -> Result<Option<String>> {
        let mut ptr_code: *const c_char = ptr::null();
        let status = unsafe { bindings::LiteRtGetCustomCode(self.raw, &mut ptr_code) };
        check(status)?;
        Ok(unsafe { shim::cstr_to_cow(ptr_code) }.map(|s| s.into_owned()))
    }

    /// 自定义算子选项字节。
    pub fn custom_options(&self) -> Result<&[u8]> {
        let mut data: *const u8 = ptr::null();
        let mut len: i32 = 0;
        let status = unsafe { bindings::LiteRtGetCustomOptions(self.raw, &mut data, &mut len) };
        check(status)?;
        if data.is_null() || len <= 0 {
            return Ok(&[]);
        }
        Ok(unsafe { core::slice::from_raw_parts(data, len as usize) })
    }

    /// 输入张量数量。
    pub fn num_inputs(&self) -> Result<usize> {
        let mut n: usize = 0;
        let status = unsafe { bindings::LiteRtGetNumOpInputs(self.raw, &mut n) };
        check(status)?;
        Ok(n)
    }

    /// 第 `index` 个输入张量。
    pub fn input(&self, index: usize) -> Result<Tensor<'m>> {
        let mut raw: bindings::LiteRtTensor = ptr::null_mut();
        let status = unsafe { bindings::LiteRtGetOpInput(self.raw, index, &mut raw) };
        check(status)?;
        Ok(Tensor { raw: non_null(raw, "LiteRtTensor")?, _model: std::marker::PhantomData })
    }

    /// 输出张量数量。
    pub fn num_outputs(&self) -> Result<usize> {
        let mut n: usize = 0;
        let status = unsafe { bindings::LiteRtGetNumOpOutputs(self.raw, &mut n) };
        check(status)?;
        Ok(n)
    }

    /// 第 `index` 个输出张量。
    pub fn output(&self, index: usize) -> Result<Tensor<'m>> {
        let mut raw: bindings::LiteRtTensor = ptr::null_mut();
        let status = unsafe { bindings::LiteRtGetOpOutput(self.raw, index, &mut raw) };
        check(status)?;
        Ok(Tensor { raw: non_null(raw, "LiteRtTensor")?, _model: std::marker::PhantomData })
    }
}

// ---- 工具函数 ----

pub(crate) fn str_to_cstring(s: &str) -> Result<std::ffi::CString> {
    std::ffi::CString::new(s).map_err(|_| Error::InvalidArgument)
}

pub(crate) fn path_to_cstring(path: &std::path::Path) -> Result<std::ffi::CString> {
    // Windows 与 Unix 的 OsStr 字节表示不同，这里按平台分别处理。
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(|_| Error::InvalidArgument)
    }
    #[cfg(not(unix))]
    {
        let s = path.to_string_lossy();
        std::ffi::CString::new(s.as_bytes()).map_err(|_| Error::InvalidArgument)
    }
}
