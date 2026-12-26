//! 同步事件（[`Event`]），用于 GPU / 加速器的 fence 同步。

use crate::error::{check, non_null, Result};
use crate::ffi::bindings;
use core::ptr;
use log::{debug, warn};

/// 事件类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventType {
    /// 未知。
    Unknown,
    /// 同步 fence 文件描述符。
    SyncFenceFd,
    /// OpenCL 事件。
    OpenCl,
    /// EGL 同步 fence。
    EglSyncFence,
    /// EGL 原生同步 fence。
    EglNativeSyncFence,
    /// 自定义事件。
    Custom,
}

impl EventType {
    fn from_c(v: bindings::LiteRtEventType::Type) -> Option<Self> {
        Some(match v {
            bindings::LiteRtEventType::LiteRtEventTypeUnknown => EventType::Unknown,
            bindings::LiteRtEventType::LiteRtEventTypeSyncFenceFd => EventType::SyncFenceFd,
            bindings::LiteRtEventType::LiteRtEventTypeOpenCl => EventType::OpenCl,
            bindings::LiteRtEventType::LiteRtEventTypeEglSyncFence => EventType::EglSyncFence,
            bindings::LiteRtEventType::LiteRtEventTypeEglNativeSyncFence => {
                EventType::EglNativeSyncFence
            }
            bindings::LiteRtEventType::LiteRtEventTypeCustom => EventType::Custom,
            _ => return None,
        })
    }
}

/// LiteRT 事件句柄。
pub struct Event {
    raw: bindings::LiteRtEvent,
}

impl Event {
    /// 从同步 fence 文件描述符创建事件。
    ///
    /// # fd 所有权
    /// - `owns_fd = true`：fd 的所有权移交给事件，`Drop` 时由 C 侧关闭；
    ///   调用方此后不得再 close 该 fd（否则双重关闭）。
    /// - `owns_fd = false`：fd 仍归调用方所有，事件只借用其等待能力，
    ///   事件销毁后调用方仍负责关闭 fd。
    ///
    /// 典型来源：[`crate::tensor_buffer::TensorBuffer::event_fd`] 返回的
    /// 复制 fd（dup 产物，天然归本方所有，应传 `true`）。
    pub fn from_sync_fence_fd(
        env: &crate::environment::Environment,
        fd: i32,
        owns_fd: bool,
    ) -> Result<Self> {
        let mut raw: bindings::LiteRtEvent = ptr::null_mut();
        let _g = env.lock();
        check(unsafe {
            bindings::LiteRtCreateEventFromSyncFenceFd(env.raw(), fd, owns_fd, &mut raw)
        })?;
        Ok(Self { raw: non_null(raw, "LiteRtEvent")? })
    }

    /// 创建一个受托管的事件。
    pub fn new_managed(env: &crate::environment::Environment, ty: EventType) -> Result<Self> {
        let raw_ty = match ty {
            EventType::Unknown => bindings::LiteRtEventType::LiteRtEventTypeUnknown,
            EventType::SyncFenceFd => bindings::LiteRtEventType::LiteRtEventTypeSyncFenceFd,
            EventType::OpenCl => bindings::LiteRtEventType::LiteRtEventTypeOpenCl,
            EventType::EglSyncFence => bindings::LiteRtEventType::LiteRtEventTypeEglSyncFence,
            EventType::EglNativeSyncFence => {
                bindings::LiteRtEventType::LiteRtEventTypeEglNativeSyncFence
            }
            EventType::Custom => bindings::LiteRtEventType::LiteRtEventTypeCustom,
        };
        let mut raw: bindings::LiteRtEvent = ptr::null_mut();
        let _g = env.lock();
        check(unsafe { bindings::LiteRtCreateManagedEvent(env.raw(), raw_ty, &mut raw) })?;
        Ok(Self { raw: non_null(raw, "LiteRtEvent")? })
    }

    /// 原始句柄。
    pub fn raw(&self) -> bindings::LiteRtEvent {
        self.raw
    }

    /// 事件类型。
    pub fn event_type(&self) -> Result<EventType> {
        let mut t: bindings::LiteRtEventType::Type = 0;
        check(unsafe { bindings::LiteRtGetEventEventType(self.raw, &mut t) })?;
        EventType::from_c(t).ok_or(crate::error::Error::Other(t, "unknown event type"))
    }

    /// 等待事件被触发；`timeout_ms` 为负表示无限等待。
    ///
    /// 超时返回 [`crate::Error::TimeoutExpired`] 并输出 `warn` 日志——
    /// 这是异步推理管线里最常见的"加速器迟迟未完成"现场。
    pub fn wait(&self, timeout_ms: i64) -> Result<()> {
        let start = std::time::Instant::now();
        let result = check(unsafe { bindings::LiteRtWaitEvent(self.raw, timeout_ms) });
        if let Err(e) = &result {
            if matches!(e, crate::Error::TimeoutExpired) {
                warn!(
                    "event wait timed out after {} ms (timeout_ms={})",
                    start.elapsed().as_millis(),
                    timeout_ms
                );
            }
        } else {
            debug!(
                "event wait completed in {} ms",
                start.elapsed().as_millis()
            );
        }
        result
    }

    /// 触发事件，唤醒所有等待者。
    pub fn signal(&self) -> Result<()> {
        check(unsafe { bindings::LiteRtSignalEvent(self.raw) })
    }

    /// 事件是否已被触发。
    pub fn is_signaled(&self) -> Result<bool> {
        let mut v = false;
        check(unsafe { bindings::LiteRtIsEventSignaled(self.raw, &mut v) })?;
        Ok(v)
    }

    /// 复制一份事件的同步 fence fd。
    pub fn dup_fd(&self) -> Result<i32> {
        let mut fd: i32 = -1;
        check(unsafe { bindings::LiteRtDupFdEvent(self.raw, &mut fd) })?;
        Ok(fd)
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe { bindings::LiteRtDestroyEvent(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}
