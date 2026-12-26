//! 算子选项读写封装（对应 `litert/c/litert_op_options.h`）。
//!
//! - `get_*`：从 `Op` 读取某个算子选项。
//! - `set_*`：在构建阶段把选项写回 `Op`。
//!
//! 由头文件签名自动生成，与 C ABI 一一对应。
#![allow(clippy::too_many_arguments)]

use crate::error::{check, Result};
use crate::ffi::bindings;
use crate::types::Op;

/// 读取 `LiteRtGetAddFusedActivationOption` 对应的选项。
pub fn add_fused_activation(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetAddFusedActivationOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetAveragePool2dFilterHeightOption` 对应的选项。
pub fn average_pool2d_filter_height(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetAveragePool2dFilterHeightOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetAveragePool2dFilterWidthOption` 对应的选项。
pub fn average_pool2d_filter_width(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetAveragePool2dFilterWidthOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetAveragePool2dFusedActivationOption` 对应的选项。
pub fn average_pool2d_fused_activation(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetAveragePool2dFusedActivationOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetAveragePool2dPaddingOption` 对应的选项。
pub fn average_pool2d_padding(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetAveragePool2dPaddingOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetAveragePool2dStrideHOption` 对应的选项。
pub fn average_pool2d_stride_h(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetAveragePool2dStrideHOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetAveragePool2dStrideWOption` 对应的选项。
pub fn average_pool2d_stride_w(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetAveragePool2dStrideWOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetBatchMatmulAdjXOption` 对应的选项。
pub fn batch_matmul_adj_x(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetBatchMatmulAdjXOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetBatchMatmulAdjYOption` 对应的选项。
pub fn batch_matmul_adj_y(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetBatchMatmulAdjYOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetBatchMatmulAsymmetricQuantizeInputOption` 对应的选项。
pub fn batch_matmul_asymmetric_quantize_input(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetBatchMatmulAsymmetricQuantizeInputOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConcatenationAxisOption` 对应的选项。
pub fn concatenation_axis(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConcatenationAxisOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConcatenationFusedActivationOption` 对应的选项。
pub fn concatenation_fused_activation(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConcatenationFusedActivationOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv2dDilationHOption` 对应的选项。
pub fn conv2d_dilation_h(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv2dDilationHOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv2dDilationWOption` 对应的选项。
pub fn conv2d_dilation_w(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv2dDilationWOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv2dFusedActivationOption` 对应的选项。
pub fn conv2d_fused_activation(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv2dFusedActivationOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv2dPaddingOption` 对应的选项。
pub fn conv2d_padding(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv2dPaddingOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv2dStrideHOption` 对应的选项。
pub fn conv2d_stride_h(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv2dStrideHOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv2dStrideWOption` 对应的选项。
pub fn conv2d_stride_w(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv2dStrideWOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dDilationDOption` 对应的选项。
pub fn conv3d_dilation_d(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dDilationDOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dDilationHOption` 对应的选项。
pub fn conv3d_dilation_h(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dDilationHOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dDilationWOption` 对应的选项。
pub fn conv3d_dilation_w(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dDilationWOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dFusedActivationOption` 对应的选项。
pub fn conv3d_fused_activation(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dFusedActivationOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dPaddingOption` 对应的选项。
pub fn conv3d_padding(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dPaddingOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dStrideDOption` 对应的选项。
pub fn conv3d_stride_d(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dStrideDOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dStrideHOption` 对应的选项。
pub fn conv3d_stride_h(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dStrideHOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dStrideWOption` 对应的选项。
pub fn conv3d_stride_w(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dStrideWOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dTransposeDilationDOption` 对应的选项。
pub fn conv3d_transpose_dilation_d(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dTransposeDilationDOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dTransposeDilationHOption` 对应的选项。
pub fn conv3d_transpose_dilation_h(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dTransposeDilationHOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dTransposeDilationWOption` 对应的选项。
pub fn conv3d_transpose_dilation_w(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dTransposeDilationWOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dTransposeFusedActivationOption` 对应的选项。
pub fn conv3d_transpose_fused_activation(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dTransposeFusedActivationOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dTransposePaddingOption` 对应的选项。
pub fn conv3d_transpose_padding(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dTransposePaddingOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dTransposeStrideDOption` 对应的选项。
pub fn conv3d_transpose_stride_d(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dTransposeStrideDOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dTransposeStrideHOption` 对应的选项。
pub fn conv3d_transpose_stride_h(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dTransposeStrideHOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetConv3dTransposeStrideWOption` 对应的选项。
pub fn conv3d_transpose_stride_w(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetConv3dTransposeStrideWOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetCumsumExclusiveOption` 对应的选项。
pub fn cumsum_exclusive(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetCumsumExclusiveOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetCumsumReverseOption` 对应的选项。
pub fn cumsum_reverse(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetCumsumReverseOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetCustomOptions` 对应的自定义算子选项字节。
pub fn get_custom_options(op: Op) -> Result<&'static [u8]> {
    let mut data: *const u8 = core::ptr::null();
    let mut len: i32 = 0;
    let status = unsafe { bindings::LiteRtGetCustomOptions(op.raw(), &mut data, &mut len) };
    check(status)?;
    if data.is_null() || len <= 0 {
        return Ok(&[]);
    }
    Ok(unsafe { core::slice::from_raw_parts(data, len as usize) })
}

/// 读取 `LiteRtGetDepthToSpaceBlockSizeOption` 对应的选项。
pub fn depth_to_space_block_size(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetDepthToSpaceBlockSizeOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetDepthwiseConv2dDepthMultiplierOption` 对应的选项。
pub fn depthwise_conv2d_depth_multiplier(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetDepthwiseConv2dDepthMultiplierOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetDepthwiseConv2dDilationHOption` 对应的选项。
pub fn depthwise_conv2d_dilation_h(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetDepthwiseConv2dDilationHOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetDepthwiseConv2dDilationWOption` 对应的选项。
pub fn depthwise_conv2d_dilation_w(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetDepthwiseConv2dDilationWOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetDepthwiseConv2dFusedActivationOption` 对应的选项。
pub fn depthwise_conv2d_fused_activation(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetDepthwiseConv2dFusedActivationOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetDepthwiseConv2dPaddingOption` 对应的选项。
pub fn depthwise_conv2d_padding(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetDepthwiseConv2dPaddingOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetDepthwiseConv2dStrideHOption` 对应的选项。
pub fn depthwise_conv2d_stride_h(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetDepthwiseConv2dStrideHOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetDepthwiseConv2dStrideWOption` 对应的选项。
pub fn depthwise_conv2d_stride_w(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetDepthwiseConv2dStrideWOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetDivFusedActivationOption` 对应的选项。
pub fn div_fused_activation(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetDivFusedActivationOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetFullyConnectedAsymmetricQuantizeInputOption` 对应的选项。
pub fn fully_connected_asymmetric_quantize_input(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetFullyConnectedAsymmetricQuantizeInputOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetFullyConnectedFusedActivationOption` 对应的选项。
pub fn fully_connected_fused_activation(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetFullyConnectedFusedActivationOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetFullyConnectedKeepNumDimsOption` 对应的选项。
pub fn fully_connected_keep_num_dims(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetFullyConnectedKeepNumDimsOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetFullyConnectedWeightsFormatOption` 对应的选项。
pub fn fully_connected_weights_format(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetFullyConnectedWeightsFormatOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetGatherAxisOption` 对应的选项。
pub fn gather_axis(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetGatherAxisOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetGatherBatchDimsOption` 对应的选项。
pub fn gather_batch_dims(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetGatherBatchDimsOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetGeluApproximateOption` 对应的选项。
pub fn gelu_approximate(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetGeluApproximateOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetL2Pool2dFilterHeightOption` 对应的选项。
pub fn l2_pool2d_filter_height(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetL2Pool2dFilterHeightOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetL2Pool2dFilterWidthOption` 对应的选项。
pub fn l2_pool2d_filter_width(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetL2Pool2dFilterWidthOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetL2Pool2dFusedActivationOption` 对应的选项。
pub fn l2_pool2d_fused_activation(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetL2Pool2dFusedActivationOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetL2Pool2dPaddingOption` 对应的选项。
pub fn l2_pool2d_padding(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetL2Pool2dPaddingOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetL2Pool2dStrideHOption` 对应的选项。
pub fn l2_pool2d_stride_h(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetL2Pool2dStrideHOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetL2Pool2dStrideWOption` 对应的选项。
pub fn l2_pool2d_stride_w(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetL2Pool2dStrideWOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetLeakyReluAlphaOption` 对应的选项。
pub fn leaky_relu_alpha(op: Op<'_>, value: &mut f32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetLeakyReluAlphaOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetLocalResponseNormalizationAlphaOption` 对应的选项。
pub fn local_response_normalization_alpha(op: Op<'_>, value: &mut f32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetLocalResponseNormalizationAlphaOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetLocalResponseNormalizationBetaOption` 对应的选项。
pub fn local_response_normalization_beta(op: Op<'_>, value: &mut f32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetLocalResponseNormalizationBetaOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetLocalResponseNormalizationBiasOption` 对应的选项。
pub fn local_response_normalization_bias(op: Op<'_>, value: &mut f32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetLocalResponseNormalizationBiasOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetLocalResponseNormalizationRadiusOption` 对应的选项。
pub fn local_response_normalization_radius(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetLocalResponseNormalizationRadiusOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetMaxPool2dFilterHeightOption` 对应的选项。
pub fn max_pool2d_filter_height(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetMaxPool2dFilterHeightOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetMaxPool2dFilterWidthOption` 对应的选项。
pub fn max_pool2d_filter_width(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetMaxPool2dFilterWidthOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetMaxPool2dFusedActivationOption` 对应的选项。
pub fn max_pool2d_fused_activation(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetMaxPool2dFusedActivationOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetMaxPool2dPaddingOption` 对应的选项。
pub fn max_pool2d_padding(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetMaxPool2dPaddingOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetMaxPool2dStrideHOption` 对应的选项。
pub fn max_pool2d_stride_h(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetMaxPool2dStrideHOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetMaxPool2dStrideWOption` 对应的选项。
pub fn max_pool2d_stride_w(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetMaxPool2dStrideWOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetMeanKeepDimsOption` 对应的选项。
pub fn mean_keep_dims(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetMeanKeepDimsOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetMirrorPadModeOption` 对应的选项。
pub fn mirror_pad_mode(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetMirrorPadModeOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetMulFusedActivationOption` 对应的选项。
pub fn mul_fused_activation(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetMulFusedActivationOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetOneHotAxisOption` 对应的选项。
pub fn one_hot_axis(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetOneHotAxisOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetPackAxisOption` 对应的选项。
pub fn pack_axis(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetPackAxisOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetPackValuesCountOption` 对应的选项。
pub fn pack_values_count(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetPackValuesCountOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetReduceAllKeepDimsOption` 对应的选项。
pub fn reduce_all_keep_dims(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetReduceAllKeepDimsOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetReduceAnyKeepDimsOption` 对应的选项。
pub fn reduce_any_keep_dims(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetReduceAnyKeepDimsOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetReduceMaxKeepDimsOption` 对应的选项。
pub fn reduce_max_keep_dims(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetReduceMaxKeepDimsOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetReduceMinKeepDimsOption` 对应的选项。
pub fn reduce_min_keep_dims(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetReduceMinKeepDimsOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetReshapeNewShapeOption` 对应的选项（返回切片）。
pub fn get_reshape_new_shape(op: Op) -> Result<&'static [i32]> {
    let mut data: *const i32 = core::ptr::null();
    let mut len: i32 = 0;
    let status = unsafe { bindings::LiteRtGetReshapeNewShapeOption(op.raw(), &mut data, &mut len) };
    check(status)?;
    if data.is_null() || len <= 0 {
        return Ok(&[]);
    }
    Ok(unsafe { core::slice::from_raw_parts(data, len as usize) })
}

/// 读取 `LiteRtGetResizeBilinearAlignCornersOption` 对应的选项。
pub fn resize_bilinear_align_corners(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetResizeBilinearAlignCornersOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetResizeBilinearHalfPixelCenterOption` 对应的选项。
pub fn resize_bilinear_half_pixel_center(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetResizeBilinearHalfPixelCenterOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetResizeNearestNeighborAlignCornersOption` 对应的选项。
pub fn resize_nearest_neighbor_align_corners(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetResizeNearestNeighborAlignCornersOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetResizeNearestNeighborHalfPixelCenterOption` 对应的选项。
pub fn resize_nearest_neighbor_half_pixel_center(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetResizeNearestNeighborHalfPixelCenterOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetSoftmaxBetaOption` 对应的选项。
pub fn softmax_beta(op: Op<'_>, value: &mut f32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetSoftmaxBetaOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetSpaceToDepthBlockSizeOption` 对应的选项。
pub fn space_to_depth_block_size(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetSpaceToDepthBlockSizeOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetSplitNumSplitsOption` 对应的选项。
pub fn split_num_splits(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetSplitNumSplitsOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetSplitVNumSplitsOption` 对应的选项。
pub fn split_v_num_splits(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetSplitVNumSplitsOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetSqueezeDimsOption` 对应的选项（返回切片）。
pub fn get_squeeze_dims(op: Op) -> Result<&'static [i32]> {
    let mut data: *const i32 = core::ptr::null();
    let mut len: i32 = 0;
    let status = unsafe { bindings::LiteRtGetSqueezeDimsOption(op.raw(), &mut data, &mut len) };
    check(status)?;
    if data.is_null() || len <= 0 {
        return Ok(&[]);
    }
    Ok(unsafe { core::slice::from_raw_parts(data, len as usize) })
}

/// 读取 `LiteRtGetStridedSliceBeginMaskOption` 对应的选项。
pub fn strided_slice_begin_mask(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetStridedSliceBeginMaskOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetStridedSliceEllipsisMaskOption` 对应的选项。
pub fn strided_slice_ellipsis_mask(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetStridedSliceEllipsisMaskOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetStridedSliceEndMaskOption` 对应的选项。
pub fn strided_slice_end_mask(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetStridedSliceEndMaskOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetStridedSliceNewAxisMaskOption` 对应的选项。
pub fn strided_slice_new_axis_mask(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetStridedSliceNewAxisMaskOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetStridedSliceOffsetOption` 对应的选项。
pub fn strided_slice_offset(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetStridedSliceOffsetOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetStridedSliceShrinkAxisMaskOption` 对应的选项。
pub fn strided_slice_shrink_axis_mask(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetStridedSliceShrinkAxisMaskOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetSubFusedActivationOption` 对应的选项。
pub fn sub_fused_activation(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetSubFusedActivationOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetSumKeepDimsOption` 对应的选项。
pub fn sum_keep_dims(op: Op<'_>, value: &mut bool) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetSumKeepDimsOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetTransposeConvFusedActivationOption` 对应的选项。
pub fn transpose_conv_fused_activation(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetTransposeConvFusedActivationOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetTransposeConvPaddingOption` 对应的选项。
pub fn transpose_conv_padding(op: Op<'_>, value: &mut u32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetTransposeConvPaddingOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetTransposeConvStrideHOption` 对应的选项。
pub fn transpose_conv_stride_h(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetTransposeConvStrideHOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetTransposeConvStrideWOption` 对应的选项。
pub fn transpose_conv_stride_w(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetTransposeConvStrideWOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetUnpackAxisOption` 对应的选项。
pub fn unpack_axis(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetUnpackAxisOption(op.raw(), value) };
    check(status)
}

/// 读取 `LiteRtGetUnpackNumOption` 对应的选项。
pub fn unpack_num(op: Op<'_>, value: &mut i32) -> Result<()> {
    let status = unsafe { bindings::LiteRtGetUnpackNumOption(op.raw(), value) };
    check(status)
}

