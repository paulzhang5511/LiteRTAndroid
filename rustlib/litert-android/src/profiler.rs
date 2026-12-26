//! 性能分析器（[`Profiler`]）。

use crate::error::{check, non_null, Result};
use crate::ffi::bindings;
use crate::ffi::shim;
use core::ptr;
use log::debug;

/// 事件来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventSource {
    /// LiteRT 运行时。
    LiteRt,
    /// TFLite 解释器。
    TfLiteInterpreter,
    /// TFLite 委托。
    TfLiteDelegate,
}

/// 单条分析事件。
#[derive(Debug, Clone, PartialEq)]
pub struct ProfiledEvent {
    /// 事件标签。
    pub tag: String,
    /// 事件类型（位掩码，见 `LiteRtProfilerEventType`）。
    pub event_type: i32,
    /// 开始时间戳（微秒）。
    pub start_timestamp_us: u64,
    /// 耗时（微秒）。
    pub elapsed_time_us: u64,
    /// 开始内存占用。
    pub begin_mem_usage: MemoryUsage,
    /// 结束内存占用。
    pub end_mem_usage: MemoryUsage,
    /// 事件元数据 1。
    pub event_metadata1: u64,
    /// 事件元数据 2。
    pub event_metadata2: u64,
    /// 事件来源（原始枚举值）。
    pub event_source: i32,
}

/// 内存占用快照。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MemoryUsage {
    /// 累计分配字节数。
    pub total_allocated_bytes: usize,
    /// 当前占用字节数。
    pub in_use_allocated_bytes: usize,
    /// 私有内存字节数。
    pub private_footprint_bytes: usize,
}

/// 性能分析器。
pub struct Profiler {
    raw: bindings::LiteRtProfiler,
}

impl Profiler {
    /// 创建分析器；`size` 为期望的事件容量（必须为正）。
    pub fn create(size: i32) -> Result<Self> {
        let mut raw: bindings::LiteRtProfiler = ptr::null_mut();
        check(unsafe { bindings::LiteRtCreateProfiler(size, &mut raw) })?;
        Ok(Self { raw: non_null(raw, "LiteRtProfiler")? })
    }

    /// 原始句柄。
    pub fn raw(&self) -> bindings::LiteRtProfiler {
        self.raw
    }

    /// 从裸句柄包装（取得所有权，`Drop` 时销毁）。
    ///
    /// # Safety
    ///
    /// `raw` 必须是有效的 `LiteRtProfiler`，且之后不得被其他所有者销毁。
    pub(crate) unsafe fn from_raw(raw: bindings::LiteRtProfiler) -> Self {
        Self { raw }
    }

    /// 开始分析。
    pub fn start(&self) -> Result<()> {
        check(unsafe { bindings::LiteRtStartProfiler(self.raw) })
    }

    /// 停止分析。
    ///
    /// 返回前以 `debug` 记录已捕获的事件数，便于确认采样窗口是否覆盖了
    /// 目标推理（事件数为 0 通常意味着 start/stop 之间没有执行推理，
    /// 或事件来源选择错误）。
    pub fn stop(&self) -> Result<()> {
        check(unsafe { bindings::LiteRtStopProfiler(self.raw) })?;
        if let Ok(n) = self.num_events() {
            debug!("profiler stopped (num_events={})", n);
        }
        Ok(())
    }

    /// 重置分析数据。
    pub fn reset(&self) -> Result<()> {
        check(unsafe { bindings::LiteRtResetProfiler(self.raw) })
    }

    /// 设置当前事件来源。
    pub fn set_current_event_source(&self, source: EventSource) -> Result<()> {
        let raw = match source {
            EventSource::LiteRt => bindings::ProfiledEventSource::LITERT,
            EventSource::TfLiteInterpreter => bindings::ProfiledEventSource::TFLITE_INTERPRETER,
            EventSource::TfLiteDelegate => bindings::ProfiledEventSource::TFLITE_DELEGATE,
        };
        check(unsafe { bindings::LiteRtSetProfilerCurrentEventSource(self.raw, raw) })
    }

    /// 已记录的事件数量。
    pub fn num_events(&self) -> Result<usize> {
        let mut n: i32 = 0;
        check(unsafe { bindings::LiteRtGetNumProfilerEvents(self.raw, &mut n) })?;
        Ok(n.max(0) as usize)
    }

    /// 读取全部事件。
    pub fn events(&self) -> Result<Vec<ProfiledEvent>> {
        let n = self.num_events()?;
        if n == 0 {
            return Ok(Vec::new());
        }
        let mut raw_events = vec![
            bindings::ProfiledEventData {
                tag: ptr::null(),
                event_type: 0,
                start_timestamp_us: 0,
                elapsed_time_us: 0,
                begin_mem_usage: bindings::LiteRtMemoryUsage::default(),
                end_mem_usage: bindings::LiteRtMemoryUsage::default(),
                event_metadata1: 0,
                event_metadata2: 0,
                event_source: 0,
            };
            n
        ];
        check(unsafe {
            bindings::LiteRtGetProfilerEvents(self.raw, n as i32, raw_events.as_mut_ptr())
        })?;
        Ok(raw_events
            .into_iter()
            .map(|e| ProfiledEvent {
                tag: unsafe { shim::cstr_to_cow(e.tag) }
                    .map(|s| s.into_owned())
                    .unwrap_or_default(),
                event_type: e.event_type,
                start_timestamp_us: e.start_timestamp_us,
                elapsed_time_us: e.elapsed_time_us,
                event_metadata1: e.event_metadata1,
                event_metadata2: e.event_metadata2,
                event_source: e.event_source,
                begin_mem_usage: MemoryUsage {
                    total_allocated_bytes: e.begin_mem_usage.total_allocated_bytes,
                    in_use_allocated_bytes: e.begin_mem_usage.in_use_allocated_bytes,
                    private_footprint_bytes: e.begin_mem_usage.private_footprint_bytes,
                },
                end_mem_usage: MemoryUsage {
                    total_allocated_bytes: e.end_mem_usage.total_allocated_bytes,
                    in_use_allocated_bytes: e.end_mem_usage.in_use_allocated_bytes,
                    private_footprint_bytes: e.end_mem_usage.private_footprint_bytes,
                },
            })
            .collect())
    }
}

impl Drop for Profiler {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe { bindings::LiteRtDestroyProfiler(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}
