package com.litert.app.verify

import androidx.annotation.StringRes
import com.litert.app.R

/**
 * 「LiteRT 验证」页面的 MVI Contract。
 *
 * - UiState：界面渲染所需的全部状态；
 * - Intent：UI 向 ViewModel 发出的意图；
 * - Effect：ViewModel 向 UI 发出的一次性副作用。
 */
sealed interface VerifyIntent {

    /** 用户点击「运行推理」。 */
    data object RunInference : VerifyIntent

    /** 用户切换加速器（CPU / GPU / NPU）。 */
    data class SelectAccelerator(val accelerator: Accelerator) : VerifyIntent

    /** 用户点击「重建会话」：关闭当前 native 会话，验证 close / 重编译路径。 */
    data object ResetSession : VerifyIntent

    /** 用户点击「一致性对照」：同一输入分别在 CPU 与当前加速器上推理并比对数值。 */
    data object RunConsistencyCheck : VerifyIntent

    /** 用户点击「运行基准测试」：warmup 后连续推理 N 次并统计分位数。 */
    data object RunBenchmark : VerifyIntent
}

/**
 * 基准测试统计结果（单位均为毫秒）。
 *
 * 单次推理耗时波动大，必须看分位数：P50 代表稳态中位水平，
 * P95 暴露长尾抖动；最快/最慢给出波动区间。
 */
data class BenchmarkResult(
    /** 预热次数（不计入统计）。 */
    val warmupRuns: Int,
    /** 正式计时次数。 */
    val runs: Int,
    /** P50（中位数）耗时。 */
    val p50Millis: Long,
    /** P95 耗时（长尾抖动）。 */
    val p95Millis: Long,
    /** 平均耗时。 */
    val meanMillis: Long,
    /** 最快一次。 */
    val bestMillis: Long,
    /** 最慢一次。 */
    val worstMillis: Long,
)

/** 推理加速器（与 [com.litert.app.LiteRtNative.Accelerator] 对应的可选状态）。 */
enum class Accelerator {
    CPU,
    GPU,
    NPU,
}

/** 验证失败原因分类（文案全部来自 strings.xml，禁止透传底层异常文本）。 */
enum class VerifyError(@StringRes val messageRes: Int) {

    /** 模型释放或 CPU 编译失败。 */
    MODEL_LOAD_FAILED(R.string.error_model_load_failed),

    /** 输入图片读取或预处理失败。 */
    INPUT_PREPARE_FAILED(R.string.error_input_prepare_failed),

    /** 推理执行失败。 */
    INFERENCE_FAILED(R.string.error_inference_failed),

    /** 非 CPU 加速器编译失败：设备可能不支持该委托，或模型与委托不兼容。 */
    ACCELERATOR_UNAVAILABLE(R.string.error_accelerator_unavailable),
}

sealed interface VerifyEffect {

    /** 一次性轻提示（Toast）。 */
    data class ShowToast(@StringRes val messageRes: Int) : VerifyEffect
}

data class VerifyUiState(
    /** LiteRT 运行时 ABI 版本（来自 native 层）。 */
    val runtimeVersion: String? = null,
    /** 当前选中的加速器。 */
    val accelerator: Accelerator = Accelerator.CPU,
    /** 正在执行推理。 */
    val isRunning: Boolean = false,
    /** native 会话已建立（编译完成并持有句柄）。 */
    val hasSession: Boolean = false,
    /** 最近一次模型编译耗时（毫秒）；null 表示尚未编译。 */
    val compileMillis: Long? = null,
    /** 模型签名数量（来自 LiteRT 自省 API）。 */
    val signatureCount: Int? = null,
    /** 默认签名第 0 个输入张量名。 */
    val inputName: String? = null,
    /** 默认签名第 0 个输出张量名。 */
    val outputName: String? = null,
    /** Top-1 分类标签；null 表示尚未得到结果。 */
    val topLabel: String? = null,
    /** Top-1 softmax 置信度（0..1）；null 表示尚未得到结果。 */
    val topConfidence: Float? = null,
    /** 本次推理耗时（毫秒），不含编译；null 表示尚未测量。 */
    val elapsedMillis: Long? = null,
    /** 一致性对照对象（参与比对的非 CPU 加速器）；null 表示尚未对照。 */
    val comparePeer: Accelerator? = null,
    /** 一致性对照的余弦相似度（1 为完全一致）；null 表示尚未对照。 */
    val cosineSimilarity: Float? = null,
    /** 一致性对照的最大绝对偏差（逐元素最差情况）；null 表示尚未对照。 */
    val maxAbsDeviation: Float? = null,
    /** 基准测试统计结果；null 表示尚未运行。 */
    val benchmark: BenchmarkResult? = null,
    /** 最近一次失败原因；null 表示当前无错误。 */
    val error: VerifyError? = null,
)
