package com.litert.app.sam

import androidx.annotation.StringRes
import com.litert.app.R
import com.litert.app.LiteRtNative
import com.litert.app.verify.Accelerator

/**
 * 「SAM 演示」页 MVI Contract：状态、意图、副作用与错误四件套。
 */
object SamContract {

    /** 页面状态：单向数据流的唯一事实来源。 */
    data class UiState(
        /** 当前选定的推理加速器。 */
        val accelerator: Accelerator = Accelerator.CPU,
        /** 是否正在执行后台推理任务（编码 / 解码）。 */
        val isRunning: Boolean = false,
        /** 是否已创建双模型会话。 */
        val hasSession: Boolean = false,
        /** 会话创建（含双模型编译）耗时，ms。 */
        val createMillis: Long? = null,
        /** 演示图像（1024×1024，与模型输入同空间）。 */
        val imageBitmap: android.graphics.Bitmap? = null,
        /** 是否已完成整图编码（完成前点击无效）。 */
        val encoded: Boolean = false,
        /** 整图编码耗时，ms。 */
        val encodeMillis: Long? = null,
        /** 最近一次点击的坐标（1024 模型空间）。 */
        val tapPoint: android.graphics.PointF? = null,
        /** 最近一次点击的二值掩码（256×256，0.0/1.0）。 */
        val mask: FloatArray? = null,
        /** 最近一次解码耗时，ms。 */
        val decodeMillis: Long? = null,
        /** 掩码覆盖率（正样本占比 0..1）。 */
        val maskRatio: Float? = null,
        /** 待展示的错误；消费后置 null。 */
        val error: SamError? = null,
    )

    /** 用户意图：全部经 ViewModel 消费，Composable 只负责转发。 */
    sealed interface UiIntent {
        /** 切换加速器（下次编码生效）。 */
        data class SelectAccelerator(val accelerator: Accelerator) : UiIntent

        /** 创建会话并对整图执行编码器推理。 */
        data object Encode : UiIntent

        /** 点击图像（坐标已换算到 1024 模型空间）。 */
        data class Tap(val x: Float, val y: Float) : UiIntent

        /** 释放会话并清空全部结果。 */
        data object Reset : UiIntent
    }

    /** 一次性副作用。 */
    sealed interface UiEffect {
        /** 以 Toast 展示一条提示文案。 */
        data class ShowToast(@StringRes val messageRes: Int) : UiEffect
    }

    /** 页面级错误：文案资源随枚举携带，避免硬编码。 */
    enum class SamError(@StringRes val messageRes: Int) {
        /** 演示图像加载失败。 */
        IMAGE_LOAD_FAILED(R.string.sam_error_image_load),

        /** 会话创建 / 模型加载失败。 */
        SESSION_CREATE_FAILED(R.string.sam_error_session_create),

        /** 整图编码失败。 */
        ENCODE_FAILED(R.string.sam_error_encode),

        /** 点击解码失败。 */
        DECODE_FAILED(R.string.sam_error_decode),
    }

    /** 模型输入空间边长（正方形），与 Rust 侧 `MODEL_SPACE` 一致。 */
    const val MODEL_SPACE: Int = 1024

    /** 掩码元素数（256×256），与 `SamHandle.MASK_ELEMENT_COUNT` 一致。 */
    val MASK_ELEMENT_COUNT: Int = LiteRtNative.SamHandle.MASK_ELEMENT_COUNT
}
