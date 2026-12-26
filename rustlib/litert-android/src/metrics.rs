//! 指标收集（[`Metrics`]）与委托指标（[`DelegationMetrics`]）。

use crate::error::{check, non_null, Result};
use crate::ffi::bindings;
use crate::ffi::shim;
use core::ptr;
use log::debug;

/// 单个指标（名称 + 值）。
#[derive(Debug, Clone, PartialEq)]
pub struct Metric {
    /// 指标名称。
    pub name: String,
    /// 指标值。
    pub value: MetricValue,
}

/// 指标值。
#[derive(Debug, Clone, PartialEq)]
pub enum MetricValue {
    /// 布尔值。
    Bool(bool),
    /// 整数值。
    Int(i64),
    /// 浮点值。
    Real(f64),
    /// 字符串值。
    Str(String),
    /// 其他/未知类型。
    Other,
}

/// 指标集合。
pub struct Metrics {
    raw: bindings::LiteRtMetrics,
}

impl Metrics {
    /// 创建空的指标集合。
    pub fn create() -> Result<Self> {
        let mut raw: bindings::LiteRtMetrics = ptr::null_mut();
        check(unsafe { bindings::LiteRtCreateMetrics(&mut raw) })?;
        Ok(Self { raw: non_null(raw, "LiteRtMetrics")? })
    }

    /// 原始句柄。
    pub fn raw(&self) -> bindings::LiteRtMetrics {
        self.raw
    }

    /// 指标数量。
    pub fn len(&self) -> Result<usize> {
        let mut n: i32 = 0;
        check(unsafe { bindings::LiteRtGetNumMetrics(self.raw, &mut n) })?;
        Ok(n.max(0) as usize)
    }

    /// 是否为空。
    pub fn is_empty(&self) -> Result<bool> {
        Ok(self.len()? == 0)
    }

    /// 读取第 `index` 个指标。
    pub fn get(&self, index: usize) -> Result<Metric> {
        let mut raw = bindings::LiteRtMetric {
            name: ptr::null(),
            value: bindings::LiteRtAny::default(),
        };
        check(unsafe { bindings::LiteRtGetMetric(self.raw, index as i32, &mut raw) })?;
        let name = unsafe { shim::cstr_to_cow(raw.name) }
            .map(|s| s.into_owned())
            .unwrap_or_default();
        let value = unsafe {
            match raw.value.type_ {
                bindings::LiteRtAnyType::kLiteRtAnyTypeBool => {
                    MetricValue::Bool(raw.value.__bindgen_anon_1.bool_value)
                }
                bindings::LiteRtAnyType::kLiteRtAnyTypeInt => {
                    MetricValue::Int(raw.value.__bindgen_anon_1.int_value)
                }
                bindings::LiteRtAnyType::kLiteRtAnyTypeReal => {
                    MetricValue::Real(raw.value.__bindgen_anon_1.real_value)
                }
                bindings::LiteRtAnyType::kLiteRtAnyTypeString => {
                    MetricValue::Str(
                        shim::cstr_to_cow(raw.value.__bindgen_anon_1.str_value)
                            .map(|s| s.into_owned())
                            .unwrap_or_default(),
                    )
                }
                _ => MetricValue::Other,
            }
        };
        Ok(Metric { name, value })
    }

    /// 追加一个指标。
    pub fn append(&mut self, metric: &Metric) -> Result<()> {
        let name = crate::types::str_to_cstring(&metric.name)?;
        // 字符串值需要额外持有 CString 直到调用结束。
        let str_storage;
        let mut raw = bindings::LiteRtMetric {
            name: name.as_ptr(),
            value: bindings::LiteRtAny::default(),
        };
        match &metric.value {
            MetricValue::Bool(v) => {
                raw.value.type_ = bindings::LiteRtAnyType::kLiteRtAnyTypeBool;
                raw.value.__bindgen_anon_1.bool_value = *v;
                str_storage = None;
            }
            MetricValue::Int(v) => {
                raw.value.type_ = bindings::LiteRtAnyType::kLiteRtAnyTypeInt;
                raw.value.__bindgen_anon_1.int_value = *v;
                str_storage = None;
            }
            MetricValue::Real(v) => {
                raw.value.type_ = bindings::LiteRtAnyType::kLiteRtAnyTypeReal;
                raw.value.__bindgen_anon_1.real_value = *v;
                str_storage = None;
            }
            MetricValue::Str(s) => {
                let c = crate::types::str_to_cstring(s)?;
                raw.value.type_ = bindings::LiteRtAnyType::kLiteRtAnyTypeString;
                raw.value.__bindgen_anon_1.str_value = c.as_ptr();
                str_storage = Some(c);
            }
            MetricValue::Other => {
                raw.value.type_ = bindings::LiteRtAnyType::kLiteRtAnyTypeNone;
                str_storage = None;
            }
        }
        let status = unsafe { bindings::LiteRtAppendMetric(self.raw, &raw) };
        drop(str_storage);
        check(status)
    }
}

impl Drop for Metrics {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe { bindings::LiteRtDestroyMetrics(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}

/// 委托指标：统计某加速器接管了多少节点 / 分区。
pub struct DelegationMetrics {
    total_node_count: i32,
    accelerators: Vec<AcceleratorDelegationMetrics>,
}

/// 单个加速器的委托统计。
#[derive(Debug, Clone, PartialEq)]
pub struct AcceleratorDelegationMetrics {
    /// 加速器名称。
    pub name: String,
    /// 硬件位标志。
    pub hardware_type: i32,
    /// 被委托的节点数。
    pub delegated_node_count: i32,
    /// 分区数。
    pub partition_count: i32,
}

impl DelegationMetrics {
    /// 从 `LiteRtDelegationMetrics` 句柄读取（不取得所有权）。
    ///
    /// # Safety
    ///
    /// `raw` 必须为有效句柄。
    pub(crate) unsafe fn from_raw(raw: bindings::LiteRtDelegationMetricsConst) -> Result<Self> {
        let mut total_node_count: i32 = 0;
        check(unsafe { bindings::LiteRtGetDelegationMetricsTotalNodeCount(raw, &mut total_node_count) })?;
        let mut num_accel: usize = 0;
        check(unsafe { bindings::LiteRtGetNumDelegationMetricsAccelerators(raw, &mut num_accel) })?;
        let mut accelerators = Vec::with_capacity(num_accel);
        for i in 0..num_accel {
            let mut acc: bindings::LiteRtAcceleratorDelegationMetricsConst = ptr::null();
            check(unsafe {
                bindings::LiteRtGetDelegationMetricsAccelerator(raw, i, &mut acc)
            })?;
            let mut ptr_name: *const core::ffi::c_char = ptr::null();
            check(unsafe {
                bindings::LiteRtGetAcceleratorDelegationMetricsName(acc, &mut ptr_name)
            })?;
            let name = unsafe { shim::cstr_to_cow(ptr_name) }
                .map(|s| s.into_owned())
                .unwrap_or_default();
            let mut hardware_type: i32 = 0;
            check(unsafe {
                bindings::LiteRtGetAcceleratorDelegationMetricsHardwareType(acc, &mut hardware_type)
            })?;
            let mut delegated_node_count: i32 = 0;
            check(unsafe {
                bindings::LiteRtGetAcceleratorDelegationMetricsDelegatedNodeCount(
                    acc,
                    &mut delegated_node_count,
                )
            })?;
            let mut partition_count: i32 = 0;
            check(unsafe {
                bindings::LiteRtGetAcceleratorDelegationMetricsPartitionCount(acc, &mut partition_count)
            })?;
            accelerators.push(AcceleratorDelegationMetrics {
                name,
                hardware_type,
                delegated_node_count,
                partition_count,
            });
        }
        debug!(
            "delegation metrics loaded (total_node_count={}, num_accelerators={})",
            total_node_count,
            accelerators.len()
        );
        Ok(Self { total_node_count, accelerators })
    }

    /// 总节点数。
    pub fn total_node_count(&self) -> i32 {
        self.total_node_count
    }

    /// 各加速器统计。
    pub fn accelerators(&self) -> &[AcceleratorDelegationMetrics] {
        &self.accelerators
    }
}
