//! 张量缓冲区（[`TensorBuffer`]）及其要求（[`TensorBufferRequirements`]）。
//!
//! 缓冲区既可以由 LiteRT 托管分配（[`TensorBuffer::new_managed`]），
//! 也可以包装调用方提供的主机内存（[`TensorBuffer::from_host_memory`]）。
//! 读写通过 RAII 锁守卫完成，保证同一时刻只有一个访问者。

use crate::error::{check, non_null, Error, Result};
use crate::ffi::bindings;
use crate::types::{ElementType, Layout};
use core::ffi::c_void;
use core::marker::PhantomData;
use core::ptr;
use log::{debug, warn};
use std::ops::{Deref, DerefMut};
use std::sync::Mutex;

/// 张量缓冲区的后端类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TensorBufferType {
    /// 未知。
    Unknown,
    /// CPU 主机内存。
    HostMemory,
    /// Android Hardware Buffer。
    Ahwb,
    /// Android ION 缓冲区。
    Ion,
    /// Linux DMA-BUF。
    DmaBuf,
    /// Qualcomm FastRPC。
    FastRpc,
    /// OpenGL buffer。
    GlBuffer,
    /// OpenGL texture。
    GlTexture,
    /// OpenCL buffer。
    OpenClBuffer,
    /// OpenCL FP16 buffer。
    OpenClBufferFp16,
    /// OpenCL texture。
    OpenClTexture,
    /// OpenCL FP16 texture。
    OpenClTextureFp16,
    /// OpenCL packed buffer。
    OpenClBufferPacked,
}

impl TensorBufferType {
    fn to_c(self) -> bindings::LiteRtTensorBufferType::Type {
        use bindings::LiteRtTensorBufferType as T;
        match self {
            TensorBufferType::Unknown => T::kLiteRtTensorBufferTypeUnknown,
            TensorBufferType::HostMemory => T::kLiteRtTensorBufferTypeHostMemory,
            TensorBufferType::Ahwb => T::kLiteRtTensorBufferTypeAhwb,
            TensorBufferType::Ion => T::kLiteRtTensorBufferTypeIon,
            TensorBufferType::DmaBuf => T::kLiteRtTensorBufferTypeDmaBuf,
            TensorBufferType::FastRpc => T::kLiteRtTensorBufferTypeFastRpc,
            TensorBufferType::GlBuffer => T::kLiteRtTensorBufferTypeGlBuffer,
            TensorBufferType::GlTexture => T::kLiteRtTensorBufferTypeGlTexture,
            TensorBufferType::OpenClBuffer => T::kLiteRtTensorBufferTypeOpenClBuffer,
            TensorBufferType::OpenClBufferFp16 => T::kLiteRtTensorBufferTypeOpenClBufferFp16,
            TensorBufferType::OpenClTexture => T::kLiteRtTensorBufferTypeOpenClTexture,
            TensorBufferType::OpenClTextureFp16 => T::kLiteRtTensorBufferTypeOpenClTextureFp16,
            TensorBufferType::OpenClBufferPacked => T::kLiteRtTensorBufferTypeOpenClBufferPacked,
        }
    }

    fn from_c(v: bindings::LiteRtTensorBufferType::Type) -> Result<Self> {
        use bindings::LiteRtTensorBufferType as T;
        Ok(match v {
            T::kLiteRtTensorBufferTypeUnknown => TensorBufferType::Unknown,
            T::kLiteRtTensorBufferTypeHostMemory => TensorBufferType::HostMemory,
            T::kLiteRtTensorBufferTypeAhwb => TensorBufferType::Ahwb,
            T::kLiteRtTensorBufferTypeIon => TensorBufferType::Ion,
            T::kLiteRtTensorBufferTypeDmaBuf => TensorBufferType::DmaBuf,
            T::kLiteRtTensorBufferTypeFastRpc => TensorBufferType::FastRpc,
            T::kLiteRtTensorBufferTypeGlBuffer => TensorBufferType::GlBuffer,
            T::kLiteRtTensorBufferTypeGlTexture => TensorBufferType::GlTexture,
            T::kLiteRtTensorBufferTypeOpenClBuffer => TensorBufferType::OpenClBuffer,
            T::kLiteRtTensorBufferTypeOpenClBufferFp16 => TensorBufferType::OpenClBufferFp16,
            T::kLiteRtTensorBufferTypeOpenClTexture => TensorBufferType::OpenClTexture,
            T::kLiteRtTensorBufferTypeOpenClTextureFp16 => TensorBufferType::OpenClTextureFp16,
            T::kLiteRtTensorBufferTypeOpenClBufferPacked => TensorBufferType::OpenClBufferPacked,
            other => return Err(Error::Other(other, "unknown tensor buffer type")),
        })
    }
}

/// 张量缓冲区要求：支持的缓冲区类型、字节大小、对齐。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TensorBufferRequirements {
    buffer_size: usize,
    alignment: usize,
    supported_types: Vec<TensorBufferType>,
}

impl TensorBufferRequirements {
    /// 从 C 句柄读取全部信息（不取得所有权）。
    ///
    /// # Safety
    ///
    /// `raw` 必须为有效的 `LiteRtTensorBufferRequirements`。
    pub(crate) unsafe fn from_raw(raw: bindings::LiteRtTensorBufferRequirements) -> Result<Self> {
        let mut buffer_size: usize = 0;
        check(unsafe { bindings::LiteRtGetTensorBufferRequirementsBufferSize(raw, &mut buffer_size) })?;

        let mut alignment: usize = 0;
        // 对齐信息是可选能力，失败时忽略。
        let _ = unsafe { bindings::LiteRtGetTensorBufferRequirementsAlignment(raw, &mut alignment) };

        let mut num_types: i32 = 0;
        check(unsafe {
            bindings::LiteRtGetNumTensorBufferRequirementsSupportedBufferTypes(raw, &mut num_types)
        })?;
        let mut supported_types = Vec::with_capacity(num_types.max(0) as usize);
        for i in 0..num_types {
            let mut t: bindings::LiteRtTensorBufferType::Type =
                bindings::LiteRtTensorBufferType::kLiteRtTensorBufferTypeUnknown;
            check(unsafe {
                bindings::LiteRtGetTensorBufferRequirementsSupportedTensorBufferType(raw, i, &mut t)
            })?;
            supported_types.push(TensorBufferType::from_c(t)?);
        }
        Ok(Self { buffer_size, alignment, supported_types })
    }

    /// 所需缓冲区字节数。
    pub fn buffer_size(&self) -> usize {
        self.buffer_size
    }

    /// 建议的字节对齐（0 表示未提供）。
    pub fn alignment(&self) -> usize {
        self.alignment
    }

    /// 支持的缓冲区类型列表。
    pub fn supported_types(&self) -> &[TensorBufferType] {
        &self.supported_types
    }
}

/// 缓冲区访问状态，用于串行化锁守卫。
///
/// 三态互斥：
/// - `Idle`：空闲，可被主机加锁（`lock_read`/`lock_write`）或被推理占用；
/// - `HostLocked`：主机正持有 RAII 锁守卫，期间禁止再次加锁、禁止推理；
/// - `InUseByRun`：正被某次 `run`/`run_async` 占用，期间禁止加锁。
///
/// 状态由 `lock_mutex`（内部 `Mutex`）保护，与 C 侧锁无关——
/// Rust 侧的这套状态机保证对同一缓冲区的"锁 ↔ 推理"两类访问互斥，
/// 避免数据竞争与并发映射同一内存导致的未定义行为。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BufferAccessState {
    /// 空闲。
    Idle,
    /// 主机持有锁守卫（`lock_read` / `lock_write`）。
    HostLocked,
    /// 正被一次推理运行占用（`begin_run` 已标记）。
    InUseByRun,
}

/// LiteRT 张量缓冲区。
///
/// 生命周期 `'a` 表示它所依赖的环境 / 编译模型的有效期。
pub struct TensorBuffer<'a> {
    raw: bindings::LiteRtTensorBuffer,
    element_type: ElementType,
    dimensions: Vec<i32>,
    layout: Option<Layout>,
    lock_mutex: Mutex<BufferAccessState>,
    _phantom: PhantomData<&'a ()>,
}

impl<'a> TensorBuffer<'a> {
    /// 使用 LiteRT 托管分配创建缓冲区。
    ///
    /// `layout` 描述张量形状；`buffer_size` 为字节数。
    ///
    /// # 清零策略
    /// 创建成功后尽力对缓冲区清零（`LiteRtClearTensorBuffer`），
    /// 避免调用方误读未初始化内存；部分后端（如 OpenCL image）不支持清零
    /// （返回 `kLiteRtStatusErrorUnsupported`），此时容忍非零初始内容，
    /// 仅记录 `debug` 日志。其余失败则销毁刚创建的句柄并返回错误，
    /// 不泄漏资源。
    pub fn new_managed(
        env: &crate::environment::Environment,
        element_type: ElementType,
        layout: Layout,
        buffer_type: TensorBufferType,
        buffer_size: usize,
    ) -> Result<Self> {
        let raw_layout = layout.to_raw();
        let tensor_type = bindings::LiteRtRankedTensorType {
            element_type: element_type.as_raw(),
            layout: raw_layout,
        };
        let mut raw: bindings::LiteRtTensorBuffer = ptr::null_mut();
        let status = unsafe {
            bindings::LiteRtCreateManagedTensorBuffer(
                env.raw(),
                buffer_type.to_c(),
                &tensor_type,
                buffer_size,
                &mut raw,
            )
        };
        check(status)?;
        let raw = non_null(raw, "LiteRtTensorBuffer")?;
        // 尽力清零，部分缓冲区类型不支持清零时忽略。
        unsafe {
            let clear = bindings::LiteRtClearTensorBuffer(raw);
            if clear != bindings::LiteRtStatus::kLiteRtStatusOk
                && clear != bindings::LiteRtStatus::kLiteRtStatusErrorUnsupported
            {
                bindings::LiteRtDestroyTensorBuffer(raw);
                return Err(Error::from_status(clear));
            } else if clear == bindings::LiteRtStatus::kLiteRtStatusErrorUnsupported {
                debug!(
                    "tensor buffer clear not supported by backend, initial content is undefined"
                );
            }
        }
        let dimensions: Vec<i32> = layout.dimensions.iter().map(|&d| d as i32).collect();
        debug!(
            "managed tensor buffer created (buffer_type={:?}, buffer_size={})",
            buffer_type,
            buffer_size
        );
        Ok(Self {
            raw,
            element_type,
            dimensions,
            layout: Some(layout),
            lock_mutex: Mutex::new(BufferAccessState::Idle),
            _phantom: PhantomData,
        })
    }

    /// 包装调用方提供的主机内存。
    ///
    /// # Safety
    ///
    /// `data` 指向的内存必须在返回的缓冲区以及任何绑定它的推理调用期间保持有效，
    /// 且不得被其他线程并发访问。
    pub unsafe fn from_host_memory(
        element_type: ElementType,
        layout: Layout,
        data: *mut c_void,
        size: usize,
    ) -> Result<Self> {
        let raw_layout = layout.to_raw();
        let tensor_type = bindings::LiteRtRankedTensorType {
            element_type: element_type.as_raw(),
            layout: raw_layout,
        };
        let mut raw: bindings::LiteRtTensorBuffer = ptr::null_mut();
        let status = unsafe {
            bindings::LiteRtCreateTensorBufferFromHostMemory(
                &tensor_type,
                data,
                size,
                None,
                &mut raw,
            )
        };
        check(status)?;
        let dimensions: Vec<i32> = layout.dimensions.iter().map(|&d| d as i32).collect();
        Ok(Self {
            raw: non_null(raw, "LiteRtTensorBuffer")?,
            element_type,
            dimensions,
            layout: Some(layout),
            lock_mutex: Mutex::new(BufferAccessState::Idle),
            _phantom: PhantomData,
        })
    }

    /// 原始句柄。
    pub fn raw(&self) -> bindings::LiteRtTensorBuffer {
        self.raw
    }

    /// 元素类型。
    pub fn element_type(&self) -> ElementType {
        self.element_type
    }

    /// 维度。
    pub fn dimensions(&self) -> &[i32] {
        &self.dimensions
    }

    /// 布局。
    pub fn layout(&self) -> Option<&Layout> {
        self.layout.as_ref()
    }

    /// 后端类型。
    pub fn buffer_type(&self) -> Result<TensorBufferType> {
        let mut t: bindings::LiteRtTensorBufferType::Type =
            bindings::LiteRtTensorBufferType::kLiteRtTensorBufferTypeUnknown;
        check(unsafe { bindings::LiteRtGetTensorBufferType(self.raw, &mut t) })?;
        TensorBufferType::from_c(t)
    }

    /// 缓冲区总字节数。
    pub fn size(&self) -> Result<usize> {
        let mut v: usize = 0;
        check(unsafe { bindings::LiteRtGetTensorBufferSize(self.raw, &mut v) })?;
        Ok(v)
    }

    /// 按元素类型打包后的字节数。
    pub fn packed_size(&self) -> Result<usize> {
        let mut v: usize = 0;
        check(unsafe { bindings::LiteRtGetTensorBufferPackedSize(self.raw, &mut v) })?;
        Ok(v)
    }

    /// 缓冲区在底层内存中的偏移。
    pub fn offset(&self) -> Result<usize> {
        let mut v: usize = 0;
        check(unsafe { bindings::LiteRtGetTensorBufferOffset(self.raw, &mut v) })?;
        Ok(v)
    }

    /// 主机内存地址（仅主机内存缓冲区有效）。
    pub fn host_memory(&self) -> Result<*mut c_void> {
        let mut p: *mut c_void = std::ptr::null_mut();
        check(unsafe { bindings::LiteRtGetTensorBufferHostMemory(self.raw, &mut p) })?;
        Ok(p)
    }

    /// 是否关联了同步事件。
    pub fn has_event(&self) -> Result<bool> {
        let mut v = false;
        check(unsafe { bindings::LiteRtHasTensorBufferEvent(self.raw, &mut v) })?;
        Ok(v)
    }

    /// 复制缓冲区关联同步事件的 sync fence fd，供跨线程非阻塞等待。
    ///
    /// 返回 `Ok(None)` 表示缓冲区未关联事件，或事件类型不是 sync fence fd；
    /// 返回 `Some(fd)` 时该 fd 归调用方所有，使用完毕后必须关闭
    /// （可交给 [`crate::event::Event::from_sync_fence_fd`] 以 `owns_fd = true`
    /// 包装，`wait` 之后由 `Drop` 自动关闭）。
    ///
    /// 典型用于 [`crate::compiled_model::CompiledModel::run_async`] 返回 `true`
    /// 之后，把 fd 传给其它线程（epoll / poll / Looper）等待加速器写完输出。
    pub fn event_fd(&self) -> Result<Option<i32>> {
        let mut has = false;
        check(unsafe { bindings::LiteRtHasTensorBufferEvent(self.raw, &mut has) })?;
        if !has {
            return Ok(None);
        }
        // 事件句柄归缓冲区所有，这里仅借用读取，不取得所有权。
        let mut event: bindings::LiteRtEvent = ptr::null_mut();
        check(unsafe { bindings::LiteRtGetTensorBufferEvent(self.raw, &mut event) })?;
        if event.is_null() {
            return Ok(None);
        }
        // 仅 sync fence fd 类型的事件可复制 fd，其余类型静默返回 None。
        let mut ty: bindings::LiteRtEventType::Type = 0;
        check(unsafe { bindings::LiteRtGetEventEventType(event, &mut ty) })?;
        if ty != bindings::LiteRtEventType::LiteRtEventTypeSyncFenceFd {
            return Ok(None);
        }
        let mut fd: i32 = -1;
        check(unsafe { bindings::LiteRtDupFdEvent(event, &mut fd) })?;
        debug!("duplicated tensor buffer sync fence fd: {}", fd);
        Ok(Some(fd))
    }

    fn lock_state(&self) -> std::sync::MutexGuard<'_, BufferAccessState> {
        self.lock_mutex.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// 以只读方式锁定缓冲区，返回零拷贝 `&[u8]` 视图。
    ///
    /// # 状态机
    /// 只有 [`BufferAccessState::Idle`] 状态才允许加锁；若缓冲区已被主机
    /// 加锁（`HostLocked`）或正被某次推理占用（`InUseByRun`），立即返回
    /// 错误并输出 `warn` 日志——这正是推理期间并发读写的典型 bug 现场。
    pub fn lock_read(&self) -> Result<TensorBufferReadLock<'_>> {
        let byte_size = self.packed_size()?;
        let mut data: *mut c_void = ptr::null_mut();
        {
            let mut state = self.lock_state();
            if *state != BufferAccessState::Idle {
                warn!(
                    "lock_read rejected: tensor buffer is in state {:?} (already locked or in use by a run)",
                    *state
                );
                return Err(Error::Other(
                    bindings::LiteRtStatus::kLiteRtStatusErrorRuntimeFailure,
                    "tensor buffer already locked or in use",
                ));
            }
            check(unsafe {
                bindings::LiteRtLockTensorBuffer(
                    self.raw,
                    &mut data,
                    bindings::LiteRtTensorBufferLockMode::kLiteRtTensorBufferLockModeRead,
                )
            })?;
            *state = BufferAccessState::HostLocked;
        }
        Ok(TensorBufferReadLock { buffer: self, ptr: data as *const u8, len: byte_size })
    }

    /// 以可写方式锁定缓冲区，返回零拷贝 `&mut [u8]` 视图。
    ///
    /// 状态机约束与 [`TensorBuffer::lock_read`] 相同。
    pub fn lock_write(&self) -> Result<TensorBufferWriteLock<'_>> {
        let byte_size = self.packed_size()?;
        let mut data: *mut c_void = ptr::null_mut();
        {
            let mut state = self.lock_state();
            if *state != BufferAccessState::Idle {
                warn!(
                    "lock_write rejected: tensor buffer is in state {:?} (already locked or in use by a run)",
                    *state
                );
                return Err(Error::Other(
                    bindings::LiteRtStatus::kLiteRtStatusErrorRuntimeFailure,
                    "tensor buffer already locked or in use",
                ));
            }
            check(unsafe {
                bindings::LiteRtLockTensorBuffer(
                    self.raw,
                    &mut data,
                    bindings::LiteRtTensorBufferLockMode::kLiteRtTensorBufferLockModeWrite,
                )
            })?;
            *state = BufferAccessState::HostLocked;
        }
        Ok(TensorBufferWriteLock { buffer: self, ptr: data as *mut u8, len: byte_size })
    }

    /// 把 `data` 写入缓冲区（要求字节数一致）。
    pub fn write(&self, data: &[u8]) -> Result<()> {
        let mut w = self.lock_write()?;
        if data.len() != w.len {
            return Err(Error::InvalidArgument);
        }
        w.as_mut().copy_from_slice(data);
        Ok(())
    }

    /// 从缓冲区读出全部字节。
    pub fn read(&self, out: &mut [u8]) -> Result<()> {
        let r = self.lock_read()?;
        if out.len() != r.len {
            return Err(Error::InvalidArgument);
        }
        out.copy_from_slice(r.as_ref());
        Ok(())
    }

    /// 把 `data` 写入缓冲区，要求元素数与缓冲区一致。
    pub fn write_elements<T: Copy>(&self, data: &[T]) -> Result<()> {
        let bytes = unsafe {
            core::slice::from_raw_parts(data.as_ptr() as *const u8, core::mem::size_of_val(data))
        };
        self.write(bytes)
    }

    /// 从缓冲区读出元素。
    pub fn read_elements<T: Copy>(&self, out: &mut [T]) -> Result<()> {
        let bytes = unsafe {
            core::slice::from_raw_parts_mut(out.as_mut_ptr() as *mut u8, core::mem::size_of_val(out))
        };
        self.read(bytes)
    }

    /// 标记缓冲区即将参与一次推理运行（内部使用）。
    pub(crate) fn begin_run(&self) -> Result<()> {
        let mut state = self.lock_state();
        if *state != BufferAccessState::Idle {
            return Err(Error::Other(
                bindings::LiteRtStatus::kLiteRtStatusErrorRuntimeFailure,
                "tensor buffer busy",
            ));
        }
        *state = BufferAccessState::InUseByRun;
        Ok(())
    }

    /// 推理结束后释放运行标记（内部使用）。
    pub(crate) fn end_run(&self) {
        let mut state = self.lock_state();
        if *state == BufferAccessState::InUseByRun {
            *state = BufferAccessState::Idle;
        }
    }
}

impl Drop for TensorBuffer<'_> {
    /// 析构缓冲区。
    ///
    /// 注意：若此时仍持有锁守卫（`HostLocked`）或缓冲区正被推理占用
    /// （`InUseByRun`），说明调用方存在生命周期 bug，这里以 `warn` 日志
    /// 指出后仍然销毁句柄（C 侧允许），不阻塞进程。
    fn drop(&mut self) {
        if !self.raw.is_null() {
            if let Ok(state) = self.lock_mutex.try_lock() {
                if *state != BufferAccessState::Idle {
                    warn!(
                        "destroying tensor buffer while in state {:?} (locks or runs must be finished first)",
                        *state
                    );
                }
            }
            debug!("destroying tensor buffer");
            unsafe { bindings::LiteRtDestroyTensorBuffer(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}

/// 只读锁守卫，`Deref<Target = [u8]>`。
#[must_use = "未使用时会立即解锁缓冲区"]
pub struct TensorBufferReadLock<'b> {
    buffer: &'b TensorBuffer<'b>,
    ptr: *const u8,
    len: usize,
}

impl Deref for TensorBufferReadLock<'_> {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        if self.len == 0 {
            return &[];
        }
        unsafe { core::slice::from_raw_parts(self.ptr, self.len) }
    }
}

impl Drop for TensorBufferReadLock<'_> {
    fn drop(&mut self) {
        let mut state = self.buffer.lock_state();
        unsafe { bindings::LiteRtUnlockTensorBuffer(self.buffer.raw) };
        *state = BufferAccessState::Idle;
    }
}

/// 可写锁守卫，`DerefMut<Target = [u8]>`。
#[must_use = "未使用时会立即解锁缓冲区"]
pub struct TensorBufferWriteLock<'b> {
    buffer: &'b TensorBuffer<'b>,
    ptr: *mut u8,
    len: usize,
}

impl Deref for TensorBufferWriteLock<'_> {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        if self.len == 0 {
            return &[];
        }
        unsafe { core::slice::from_raw_parts(self.ptr, self.len) }
    }
}

impl DerefMut for TensorBufferWriteLock<'_> {
    fn deref_mut(&mut self) -> &mut [u8] {
        if self.len == 0 {
            return &mut [];
        }
        unsafe { core::slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}

impl Drop for TensorBufferWriteLock<'_> {
    fn drop(&mut self) {
        let mut state = self.buffer.lock_state();
        unsafe { bindings::LiteRtUnlockTensorBuffer(self.buffer.raw) };
        *state = BufferAccessState::Idle;
    }
}
