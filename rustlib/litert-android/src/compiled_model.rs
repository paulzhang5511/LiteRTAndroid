//! 编译后的模型（[`CompiledModel`]）：可执行推理的核心对象。

use crate::environment::Environment;
use crate::error::{check, non_null, Result};
use crate::ffi::bindings;
use crate::options::Options;
use crate::tensor_buffer::{TensorBuffer, TensorBufferRequirements};
use crate::types::{Layout, Model, Tensor};
use core::ptr;
use log::{debug, info};
use std::sync::Mutex;

/// 编译后的模型。
///
/// 内部持有 `LiteRtCompiledModel`，并在所有方法上串行化对底层解释器的访问。
pub struct CompiledModel {
    raw: bindings::LiteRtCompiledModel,
    mutex: Mutex<()>,
}

// SAFETY: `LiteRtCompiledModelT` 内部持有单个解释器与无锁缓存，
// 通过 `mutex` 串行化所有 C API 调用，因此可跨线程共享。
unsafe impl Send for CompiledModel {}
unsafe impl Sync for CompiledModel {}

impl CompiledModel {
    /// 使用给定环境、模型与编译选项编译模型。
    ///
    /// `model` 需要可变借用，因为 LiteRT 在编译期间可能就地修改模型（解析外部权重等）。
    ///
    /// 成功时输出 `info` 日志；编译失败（含委托加载失败、算子不支持等）
    /// 由 [`check`] 以 `warn` 记录具体状态码。编译耗时是端侧推理的
    /// 关键冷启动指标，日志便于在 Logcat 中直接对照。
    pub fn create(env: &Environment, model: &mut Model, options: &Options) -> Result<Self> {
        let start = std::time::Instant::now();
        let _g = env.lock();
        let mut raw: bindings::LiteRtCompiledModel = ptr::null_mut();
        let status = unsafe {
            bindings::LiteRtCreateCompiledModel(env.raw(), model.raw(), options.raw(), &mut raw)
        };
        check(status)?;
        let raw = non_null(raw, "LiteRtCompiledModel")?;
        info!(
            "compiled model created in {} ms (hardware_options=0x{:x})",
            start.elapsed().as_millis(),
            options.hardware_accelerators().unwrap_or(0)
        );
        Ok(Self { raw, mutex: Mutex::new(()) })
    }

    /// 原始句柄。
    pub fn raw(&self) -> bindings::LiteRtCompiledModel {
        self.raw
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, ()> {
        self.mutex.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// 获取某输入张量的缓冲区要求。
    pub fn input_buffer_requirements(
        &self,
        signature_index: usize,
        input_index: usize,
    ) -> Result<TensorBufferRequirements> {
        let _g = self.lock();
        let mut raw: bindings::LiteRtTensorBufferRequirements = ptr::null_mut();
        check(unsafe {
            bindings::LiteRtGetCompiledModelInputBufferRequirements(
                self.raw,
                signature_index,
                input_index,
                &mut raw,
            )
        })?;
        let raw = non_null(raw, "LiteRtTensorBufferRequirements")?;
        let req = unsafe { TensorBufferRequirements::from_raw(raw) };
        unsafe { bindings::LiteRtDestroyTensorBufferRequirements(raw) };
        req
    }

    /// 获取某输出张量的缓冲区要求。
    pub fn output_buffer_requirements(
        &self,
        signature_index: usize,
        output_index: usize,
    ) -> Result<TensorBufferRequirements> {
        let _g = self.lock();
        let mut raw: bindings::LiteRtTensorBufferRequirements = ptr::null_mut();
        check(unsafe {
            bindings::LiteRtGetCompiledModelOutputBufferRequirements(
                self.raw,
                signature_index,
                output_index,
                &mut raw,
            )
        })?;
        let raw = non_null(raw, "LiteRtTensorBufferRequirements")?;
        let req = unsafe { TensorBufferRequirements::from_raw(raw) };
        unsafe { bindings::LiteRtDestroyTensorBufferRequirements(raw) };
        req
    }

    /// 获取输入张量当前的运行时布局。
    pub fn input_tensor_layout(&self, signature_index: usize, input_index: usize) -> Result<Layout> {
        let _g = self.lock();
        let mut layout = bindings::LiteRtLayout::default();
        check(unsafe {
            bindings::LiteRtGetCompiledModelInputTensorLayout(
                self.raw,
                signature_index,
                input_index,
                &mut layout,
            )
        })?;
        Ok(Layout::from_raw(&layout))
    }

    /// 获取全部输出张量当前的运行时布局。
    pub fn output_tensor_layouts(&self, signature_index: usize, num_outputs: usize) -> Result<Vec<Layout>> {
        if num_outputs == 0 {
            return Ok(Vec::new());
        }
        let _g = self.lock();
        let mut layouts = vec![bindings::LiteRtLayout::default(); num_outputs];
        check(unsafe {
            bindings::LiteRtGetCompiledModelOutputTensorLayouts(
                self.raw,
                signature_index,
                num_outputs,
                layouts.as_mut_ptr(),
                true,
            )
        })?;
        Ok(layouts.iter().map(Layout::from_raw).collect())
    }

    /// 按张量形状与元素类型创建托管输入缓冲区，尺寸取自缓冲区要求。
    pub fn create_input_buffer(
        &self,
        env: &Environment,
        signature_index: usize,
        input_index: usize,
        tensor: &Tensor,
        buffer_type: crate::tensor_buffer::TensorBufferType,
    ) -> Result<TensorBuffer<'_>> {
        let req = self.input_buffer_requirements(signature_index, input_index)?;
        let element_type = tensor.element_type()?;
        let layout = tensor.tensor_type()?.layout.unwrap_or_else(|| Layout::new(Vec::new()));
        TensorBuffer::new_managed(env, element_type, layout, buffer_type, req.buffer_size())
    }

    /// 按张量形状与元素类型创建托管输出缓冲区，尺寸取自缓冲区要求。
    pub fn create_output_buffer(
        &self,
        env: &Environment,
        signature_index: usize,
        output_index: usize,
        tensor: &Tensor,
        buffer_type: crate::tensor_buffer::TensorBufferType,
    ) -> Result<TensorBuffer<'_>> {
        let req = self.output_buffer_requirements(signature_index, output_index)?;
        let element_type = tensor.element_type()?;
        let layout = tensor.tensor_type()?.layout.unwrap_or_else(|| Layout::new(Vec::new()));
        TensorBuffer::new_managed(env, element_type, layout, buffer_type, req.buffer_size())
    }

    /// 调整输入张量形状（严格模式）。
    pub fn resize_input_tensor(&self, signature_index: usize, input_index: usize, dims: &[i32]) -> Result<()> {
        let _g = self.lock();
        check(unsafe {
            bindings::LiteRtCompiledModelResizeInputTensor(
                self.raw,
                signature_index,
                input_index,
                dims.as_ptr(),
                dims.len(),
            )
        })
    }

    /// 调整输入张量形状（非严格模式，对应 TFLite 的 non-strict resize）。
    pub fn resize_input_tensor_non_strict(
        &self,
        signature_index: usize,
        input_index: usize,
        dims: &[i32],
    ) -> Result<()> {
        let _g = self.lock();
        check(unsafe {
            bindings::LiteRtCompiledModelResizeInputTensorNonStrict(
                self.raw,
                signature_index,
                input_index,
                dims.as_ptr(),
                dims.len(),
            )
        })
    }

    /// 同步执行一次推理。
    ///
    /// `inputs` 与 `outputs` 必须与签名的输入 / 输出顺序一致。
    ///
    /// # 执行流程
    /// 1. 对所有输入/输出缓冲区调用 `begin_run`，将它们标记为"InUseByRun"
    ///    （正在被推理占用）；任何一次标记失败都会提前返回，已标记的缓冲区
    ///    会在函数末尾的清理循环中统一解除，不会泄漏状态；
    /// 2. 收集裸句柄数组并调用 `LiteRtRunCompiledModel`，推理本身在
    ///    `self.lock()` 保护下与其他线程的推理/查询互斥；
    /// 3. 调用 `end_run` 解除全部缓冲区的占用标记。
    ///
    /// 每次推理以 `debug` 级别输出耗时与输入/输出数量（高频路径，用 debug
    /// 避免污染 info 级日志）。
    pub fn run<'b>(
        &self,
        signature_index: usize,
        inputs: &'b [TensorBuffer<'b>],
        outputs: &'b [TensorBuffer<'b>],
    ) -> Result<()> {
        let start = std::time::Instant::now();
        for b in inputs.iter().chain(outputs.iter()) {
            b.begin_run()?;
        }
        let mut input_ptrs: Vec<bindings::LiteRtTensorBuffer> =
            inputs.iter().map(|b| b.raw()).collect();
        let mut output_ptrs: Vec<bindings::LiteRtTensorBuffer> =
            outputs.iter().map(|b| b.raw()).collect();
        let status = {
            let _g = self.lock();
            unsafe {
                bindings::LiteRtRunCompiledModel(
                    self.raw,
                    signature_index,
                    input_ptrs.len(),
                    input_ptrs.as_mut_ptr(),
                    output_ptrs.len(),
                    output_ptrs.as_mut_ptr(),
                )
            }
        };
        for b in inputs.iter().chain(outputs.iter()) {
            b.end_run();
        }
        check(status)?;
        debug!(
            "inference completed in {} ms (signature_index={}, num_inputs={}, num_outputs={})",
            start.elapsed().as_millis(),
            signature_index,
            input_ptrs.len(),
            output_ptrs.len(),
        );
        Ok(())
    }

    /// 最近一次推理耗时（纳秒）。
    pub fn last_inference_duration(&self) -> Result<i64> {
        let _g = self.lock();
        let mut ns: i64 = 0;
        check(unsafe { bindings::LiteRtGetCompiledModelLastInferenceDuration(self.raw, &mut ns) })?;
        Ok(ns)
    }

    /// 异步执行一次推理；返回是否挂起了加速器输出事件。
    ///
    /// 返回 `true` 时，输出缓冲区上的同步事件尚未触发，
    /// 调用方必须先等待 [`crate::event::Event`] 或使用阻塞式读取再访问输出。
    pub fn run_async<'b>(
        &self,
        signature_index: usize,
        inputs: &'b [TensorBuffer<'b>],
        outputs: &'b [TensorBuffer<'b>],
    ) -> Result<bool> {
        for b in inputs.iter().chain(outputs.iter()) {
            b.begin_run()?;
        }
        let mut input_ptrs: Vec<bindings::LiteRtTensorBuffer> =
            inputs.iter().map(|b| b.raw()).collect();
        let mut output_ptrs: Vec<bindings::LiteRtTensorBuffer> =
            outputs.iter().map(|b| b.raw()).collect();
        let mut is_async = false;
        let status = {
            let _g = self.lock();
            unsafe {
                bindings::LiteRtRunCompiledModelAsync(
                    self.raw,
                    signature_index,
                    input_ptrs.len(),
                    input_ptrs.as_mut_ptr(),
                    output_ptrs.len(),
                    output_ptrs.as_mut_ptr(),
                    &mut is_async,
                )
            }
        };
        for b in inputs.iter().chain(outputs.iter()) {
            b.end_run();
        }
        check(status)?;
        if is_async {
            log::debug!(
                "async inference scheduled (signature_index={}, num_inputs={}, num_outputs={}), \
                 output buffers are pending on their sync events",
                signature_index,
                input_ptrs.len(),
                output_ptrs.len(),
            );
        } else {
            debug!(
                "async inference completed synchronously (signature_index={})",
                signature_index
            );
        }
        Ok(is_async)
    }

    /// 使用调度信息执行一次推理。
    pub fn run_with_scheduling_info<'b>(
        &self,
        signature_index: usize,
        inputs: &'b [TensorBuffer<'b>],
        outputs: &'b [TensorBuffer<'b>],
        scheduling_info: &bindings::LiteRtSchedulingInfo,
    ) -> Result<()> {
        let mut input_ptrs: Vec<bindings::LiteRtTensorBuffer> =
            inputs.iter().map(|b| b.raw()).collect();
        let mut output_ptrs: Vec<bindings::LiteRtTensorBuffer> =
            outputs.iter().map(|b| b.raw()).collect();
        let _g = self.lock();
        check(unsafe {
            bindings::LiteRtRunCompiledModelWithSchedulingInfo(
                self.raw,
                signature_index,
                input_ptrs.len(),
                input_ptrs.as_mut_ptr(),
                output_ptrs.len(),
                output_ptrs.as_mut_ptr(),
                scheduling_info,
            )
        })
    }

    /// 设置编译模型的调度信息。
    pub fn set_scheduling_info(&self, scheduling_info: &bindings::LiteRtSchedulingInfo) -> Result<()> {
        let _g = self.lock();
        check(unsafe { bindings::LiteRtCompiledModelSetSchedulingInfo(self.raw, scheduling_info) })
    }

    /// 是否全由加速器执行（无 CPU 回退）。
    pub fn is_fully_accelerated(&self) -> Result<bool> {
        let _g = self.lock();
        let mut v = false;
        check(unsafe { bindings::LiteRtCompiledModelIsFullyAccelerated(self.raw, &mut v) })?;
        Ok(v)
    }

    /// 是否全由非 CPU 加速器执行。
    pub fn is_non_cpu_fully_accelerated(&self) -> Result<bool> {
        let _g = self.lock();
        let mut v = false;
        check(unsafe {
            bindings::LiteRtCompiledModelIsNonCpuFullyAccelerated(self.raw, &mut v)
        })?;
        Ok(v)
    }

    /// 启动指标收集。
    ///
    /// `detail_level` 的语义由 C 侧定义（0 为默认粒度）。
    pub fn start_metrics_collection(&self, detail_level: i32) -> Result<()> {
        let _g = self.lock();
        check(unsafe { bindings::LiteRtCompiledModelStartMetricsCollection(self.raw, detail_level) })?;
        debug!("metrics collection started (detail_level={})", detail_level);
        Ok(())
    }

    /// 停止指标收集并返回结果。
    pub fn stop_metrics_collection(&self) -> Result<crate::metrics::Metrics> {
        let _g = self.lock();
        let metrics = crate::metrics::Metrics::create()?;
        check(unsafe { bindings::LiteRtCompiledModelStopMetricsCollection(self.raw, metrics.raw()) })?;
        debug!(
            "metrics collection stopped (num_metrics={})",
            metrics.len().unwrap_or(0)
        );
        Ok(metrics)
    }

    /// 读取委托指标（各加速器接管节点 / 分区统计）。
    pub fn delegation_metrics(&self) -> Result<crate::metrics::DelegationMetrics> {
        let _g = self.lock();
        let mut raw: bindings::LiteRtDelegationMetricsConst = ptr::null();
        check(unsafe { bindings::LiteRtCompiledModelGetDelegationMetrics(self.raw, &mut raw) })?;
        unsafe { crate::metrics::DelegationMetrics::from_raw(raw) }
    }

    /// 获取与该编译模型关联的性能分析器。
    pub fn profiler(&self) -> Result<crate::profiler::Profiler> {
        let _g = self.lock();
        let mut raw: bindings::LiteRtProfiler = ptr::null_mut();
        check(unsafe { bindings::LiteRtCompiledModelGetProfiler(self.raw, &mut raw) })?;
        Ok(unsafe { crate::profiler::Profiler::from_raw(raw) })
    }

    /// 设置调度注解（key/value）。
    pub fn set_dispatch_annotation(&self, signature_index: usize, key: &str, value: &str) -> Result<()> {
        let c_key = crate::types::str_to_cstring(key)?;
        let c_value = crate::types::str_to_cstring(value)?;
        let _g = self.lock();
        check(unsafe {
            bindings::LiteRtCompiledModelSetDispatchAnnotation(
                self.raw,
                signature_index,
                c_key.as_ptr(),
                c_value.as_ptr(),
            )
        })
    }

    /// 读取调度注解。
    pub fn get_dispatch_annotation(&self, signature_index: usize, key: &str) -> Result<Option<String>> {
        let c_key = crate::types::str_to_cstring(key)?;
        let mut ptr_value: *const std::os::raw::c_char = ptr::null();
        let _g = self.lock();
        check(unsafe {
            bindings::LiteRtCompiledModelGetDispatchAnnotation(
                self.raw,
                signature_index,
                c_key.as_ptr(),
                &mut ptr_value,
            )
        })?;
        Ok(unsafe { crate::ffi::shim::cstr_to_cow(ptr_value) }.map(|s| s.into_owned()))
    }

    /// 移除调度注解。
    pub fn remove_dispatch_annotation(&self, signature_index: usize, key: &str) -> Result<()> {
        let c_key = crate::types::str_to_cstring(key)?;
        let _g = self.lock();
        check(unsafe {
            bindings::LiteRtCompiledModelRemoveDispatchAnnotation(
                self.raw,
                signature_index,
                c_key.as_ptr(),
            )
        })
    }

    /// 立即向 NPU（Dispatch API）注册张量缓冲区。
    pub fn register_tensor_buffer(&self, buffer: &TensorBuffer<'_>) -> Result<()> {
        let _g = self.lock();
        check(unsafe { bindings::LiteRtCompiledModelRegisterTensorBuffer(self.raw, buffer.raw()) })
    }

    /// 注销此前注册的张量缓冲区。
    pub fn unregister_tensor_buffer(&self, buffer: &TensorBuffer<'_>) -> Result<()> {
        let _g = self.lock();
        check(unsafe { bindings::LiteRtCompiledModelUnregisterTensorBuffer(self.raw, buffer.raw()) })
    }

    /// 清空编译模型累积的错误信息。
    pub fn clear_errors(&self) -> Result<()> {
        let _g = self.lock();
        check(unsafe { bindings::LiteRtCompiledModelClearErrors(self.raw) })
    }

    /// 读取编译模型累积的错误信息（可能为空）。
    pub fn error_messages(&self) -> Result<Option<String>> {
        let _g = self.lock();
        let mut ptr_msg: *mut std::os::raw::c_char = ptr::null_mut();
        check(unsafe { bindings::LiteRtCompiledModelGetErrorMessages(self.raw, &mut ptr_msg) })?;
        if ptr_msg.is_null() {
            return Ok(None);
        }
        Ok(unsafe { crate::ffi::shim::cstr_to_cow(ptr_msg) }.map(|s| s.into_owned()))
    }
}

impl Drop for CompiledModel {
    /// 析构编译模型。
    ///
    /// 必须先于所属 [`Environment`] 释放（通常由词法作用域保证）。
    /// 以 `debug` 日志记录，用于排查推理对象生命周期问题。
    fn drop(&mut self) {
        if !self.raw.is_null() {
            debug!("destroying compiled model");
            unsafe { bindings::LiteRtDestroyCompiledModel(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}
