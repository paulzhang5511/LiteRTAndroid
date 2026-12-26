package com.litert.app.verify

import android.app.Application
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.litert.app.LiteRtNative
import timber.log.Timber
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import kotlin.math.abs
import kotlin.math.sqrt

/**
 * 「LiteRT 验证」页面的 ViewModel。
 *
 * 职责：
 * - 读取 LiteRT 运行时 ABI 版本（native 层）；
 * - 编译模型并持有 native 会话句柄，实现「编译一次、推理 N 次」的复用路径；
 * - 切换加速器或点击「重建会话」时关闭旧句柄并重新编译，验证 close / 重编译路径；
 * - 把 assets 中的验证模型释放到缓存目录，解码验证输入并转成 float 张量；
 * - 在后台线程执行推理，分别统计编译耗时与推理耗时，把 Top-1 结果回写 UiState。
 */
class VerifyViewModel(application: Application) : AndroidViewModel(application) {

    private val _uiState = MutableStateFlow(VerifyUiState())
    val uiState: StateFlow<VerifyUiState> = _uiState

    private val _effect = Channel<VerifyEffect>(Channel.BUFFERED)
    val effect: Flow<VerifyEffect> = _effect.receiveAsFlow()

    private val appContext: Context
        get() = getApplication<Application>()

    /** 当前持有的 native 会话句柄；null 表示尚未编译。 */
    private var session: LiteRtNative.Handle? = null

    /** 当前会话编译时使用的加速器；与 [uiState] 中的选择不一致时需要重新编译。 */
    private var sessionAccelerator: Accelerator? = null

    /**
     * 一致性对照用的 CPU 参考会话（懒编译，跨多次对照复用）。
     *
     * 与主会话 [session] 独立持有，保证对照双方在各自加速器上各自编译。
     */
    private var cpuReferenceSession: LiteRtNative.Handle? = null

    init {
        // 首次进入即读取运行时版本（native 库随 Kotlin 对象初始化加载）。
        _uiState.update {
            it.copy(
                runtimeVersion = runCatching { LiteRtNative.nativeVersion() }
                    .onFailure { e -> Timber.w(e, "read native version failed") }
                    .getOrNull(),
            )
        }
    }

    override fun onCleared() {
        // ViewModel 销毁时同步释放 native 会话，避免句柄泄漏；close 保证只释放一次。
        runCatching { session?.close() }
            .onFailure { e -> Timber.w(e, "close session on cleared failed") }
        runCatching { cpuReferenceSession?.close() }
            .onFailure { e -> Timber.w(e, "close cpu reference session on cleared failed") }
        session = null
        sessionAccelerator = null
        cpuReferenceSession = null
        super.onCleared()
    }

    fun onIntent(intent: VerifyIntent) {
        when (intent) {
            is VerifyIntent.SelectAccelerator -> {
                _uiState.update { it.copy(accelerator = intent.accelerator) }
            }

            VerifyIntent.RunInference -> runInference()

            VerifyIntent.ResetSession -> resetSession()

            VerifyIntent.RunConsistencyCheck -> runConsistencyCheck()

            VerifyIntent.RunBenchmark -> runBenchmark()
        }
    }

    /** 执行一次推理：必要时先编译（重建会话），随后只调 run()。 */
    private fun runInference() {
        if (_uiState.value.isRunning) return
        val accelerator = _uiState.value.accelerator
        _uiState.update {
            it.copy(isRunning = true, topLabel = null, topConfidence = null, elapsedMillis = null, error = null)
        }
        viewModelScope.launch {
            val error = withContext(Dispatchers.Default) { runPipeline(accelerator) }
            _uiState.update { it.copy(isRunning = false, error = error ?: it.error) }
            if (error != null) {
                _effect.send(VerifyEffect.ShowToast(error.messageRes))
            }
        }
    }

    /**
     * 在后台线程执行完整验证流水线；返回失败原因，成功返回 null。
     *
     * 所有底层异常只写入英文日志，不直接透传到 UI。
     */
    private fun runPipeline(accelerator: Accelerator): VerifyError? {
        try {
            // 1. 会话复用：句柄仍有效且加速器一致时跳过编译；
            //    切换加速器会先关闭旧会话再按新加速器编译。
            if (session == null || !session!!.isValid || sessionAccelerator != accelerator) {
                closeSession()
                val sessionError = compileSession(accelerator)
                if (sessionError != null) return sessionError
            }
            val currentSession = session ?: return VerifyError.INFERENCE_FAILED

            // 2. 输入与标签准备。
            val input = try {
                prepareInput(appContext)
            } catch (error: Throwable) {
                Timber.e(error, "prepare input failed")
                return VerifyError.INPUT_PREPARE_FAILED
            }
            val labels = try {
                loadLabels(appContext)
            } catch (error: Throwable) {
                Timber.e(error, "load labels failed")
                return VerifyError.INPUT_PREPARE_FAILED
            }

            // 3. 推理计时（仅 nativeRun 调用，不含编译）。
            val output = FloatArray(LABEL_COUNT)
            val runStart = System.currentTimeMillis()
            val ok = currentSession.run(input, output)
            val inferenceMillis = System.currentTimeMillis() - runStart
            if (!ok) {
                Timber.w("native run returned false")
                return VerifyError.INFERENCE_FAILED
            }

            // 4. 结果解析：对 Top-1 下标做边界检查，维度异常记录英文日志。
            //    本模型输出已是 softmax 概率（输出名为 Predictions/Softmax，
            //    实测总和为 1），直接取 argmax 位置的值作为置信度，不再二次归一化。
            val (topIndex, confidence) = argmaxTop1(output)
            val label = labels.getOrNull(topIndex)
            if (label == null) {
                Timber.w("top index %d out of labels bounds, labels=%d", topIndex, labels.size)
                return VerifyError.INPUT_PREPARE_FAILED
            }
            _uiState.update {
                it.copy(topLabel = label, topConfidence = confidence, elapsedMillis = inferenceMillis)
            }
            Timber.i(
                "inference done, accelerator=%s, topIndex=%d, confidence=%.4f, inferenceMillis=%d",
                accelerator, topIndex, confidence, inferenceMillis,
            )
            return null
        } catch (error: Throwable) {
            Timber.e(error, "native inference threw")
            return VerifyError.INFERENCE_FAILED
        }
    }

    /**
     * 编译并持有新的 native 会话；成功后把编译耗时与签名自省信息回写 UiState。
     *
     * 返回失败原因，成功返回 null。
     */
    private fun compileSession(accelerator: Accelerator): VerifyError? {
        val modelFile = try {
            extractAsset(appContext, MODEL_ASSET)
        } catch (error: Throwable) {
            Timber.e(error, "extract model failed")
            return VerifyError.MODEL_LOAD_FAILED
        }
        val nativeAccelerator = when (accelerator) {
            Accelerator.CPU -> LiteRtNative.Accelerator.CPU
            Accelerator.GPU -> LiteRtNative.Accelerator.GPU
            Accelerator.NPU -> LiteRtNative.Accelerator.NPU
        }
        val compileStart = System.currentTimeMillis()
        val handle = LiteRtNative.compileFromFile(modelFile.absolutePath, nativeAccelerator)
        val compileMillis = System.currentTimeMillis() - compileStart
        if (handle == null) {
            Timber.w("compile model returned null, accelerator=%s", accelerator)
            // CPU 失败大概率是模型/资源问题；非 CPU 失败通常是设备不支持该委托。
            return if (accelerator == Accelerator.CPU) {
                VerifyError.MODEL_LOAD_FAILED
            } else {
                VerifyError.ACCELERATOR_UNAVAILABLE
            }
        }
        session = handle
        sessionAccelerator = accelerator

        // 签名自省：读取张量名等只读信息，失败不影响推理主流程。
        val signatureCount = runCatching { handle.signatureCount }
            .onFailure { e -> Timber.w(e, "read signature count failed") }
            .getOrDefault(0)
        val inputName = runCatching { handle.inputName(0) }
            .onFailure { e -> Timber.w(e, "read input name failed") }
            .getOrNull()
            ?.takeIf { it.isNotBlank() }
        val outputName = runCatching { handle.outputName(0) }
            .onFailure { e -> Timber.w(e, "read output name failed") }
            .getOrNull()
            ?.takeIf { it.isNotBlank() }
        _uiState.update {
            it.copy(
                hasSession = true,
                compileMillis = compileMillis,
                signatureCount = signatureCount,
                inputName = inputName,
                outputName = outputName,
            )
        }
        Timber.i(
            "session compiled, accelerator=%s, compileMillis=%d, signatures=%d",
            accelerator, compileMillis, signatureCount,
        )
        return null
    }

    /**
     * 执行一次一致性对照：同一输入分别在 CPU 与当前加速器上推理，
     * 计算输出向量的余弦相似度与最大绝对偏差。
     *
     * 这是 GPU / NPU 委托数值正确性的直接验证手段：
     * 余弦相似度衡量整体分布一致性，最大绝对偏差暴露逐元素最差情况。
     */
    private fun runConsistencyCheck() {
        if (_uiState.value.isRunning) return
        val accelerator = _uiState.value.accelerator
        _uiState.update {
            it.copy(
                isRunning = true,
                comparePeer = null,
                cosineSimilarity = null,
                maxAbsDeviation = null,
                error = null,
            )
        }
        viewModelScope.launch {
            val error = withContext(Dispatchers.Default) { comparisonPipeline(accelerator) }
            _uiState.update { it.copy(isRunning = false, error = error ?: it.error) }
            if (error != null) {
                _effect.send(VerifyEffect.ShowToast(error.messageRes))
            }
        }
    }

    /**
     * 在后台线程执行对照流水线；返回失败原因，成功返回 null。
     *
     * 流程：确保 CPU 参考会话与当前加速器会话 → 同一输入各推理一次 →
     * 计算余弦相似度与最大绝对偏差并回写 UiState。
     */
    private fun comparisonPipeline(accelerator: Accelerator): VerifyError? {
        try {
            // 1. CPU 参考会话（懒编译，跨多次对照复用）。
            if (cpuReferenceSession == null || !cpuReferenceSession!!.isValid) {
                closeCpuReferenceSession()
                val modelFile = try {
                    extractAsset(appContext, MODEL_ASSET)
                } catch (error: Throwable) {
                    Timber.e(error, "extract model for reference session failed")
                    return VerifyError.MODEL_LOAD_FAILED
                }
                val reference = LiteRtNative.compileFromFile(
                    modelFile.absolutePath,
                    LiteRtNative.Accelerator.CPU,
                )
                if (reference == null) {
                    Timber.w("compile cpu reference model returned null")
                    return VerifyError.MODEL_LOAD_FAILED
                }
                cpuReferenceSession = reference
            }

            // 2. 当前加速器会话（复用主会话；加速器变化时重编译）。
            if (session == null || !session!!.isValid || sessionAccelerator != accelerator) {
                closeSession()
                val sessionError = compileSession(accelerator)
                if (sessionError != null) return sessionError
            }
            val referenceSession = cpuReferenceSession ?: return VerifyError.INFERENCE_FAILED
            val currentSession = session ?: return VerifyError.INFERENCE_FAILED

            // 3. 同一输入各推理一次。
            val input = try {
                prepareInput(appContext)
            } catch (error: Throwable) {
                Timber.e(error, "prepare input for comparison failed")
                return VerifyError.INPUT_PREPARE_FAILED
            }
            val referenceOutput = FloatArray(LABEL_COUNT)
            if (!referenceSession.run(input, referenceOutput)) {
                Timber.w("reference cpu run returned false")
                return VerifyError.INFERENCE_FAILED
            }
            val currentOutput = FloatArray(LABEL_COUNT)
            if (!currentSession.run(input, currentOutput)) {
                Timber.w("peer accelerator run returned false, accelerator=%s", accelerator)
                return VerifyError.INFERENCE_FAILED
            }

            // 4. 数值一致性指标。
            var dotProduct = 0f
            var referenceNorm = 0f
            var currentNorm = 0f
            var maxAbsDeviation = 0f
            for (i in referenceOutput.indices) {
                val a = referenceOutput[i]
                val b = currentOutput[i]
                dotProduct += a * b
                referenceNorm += a * a
                currentNorm += b * b
                val deviation = abs(a - b)
                if (deviation > maxAbsDeviation) maxAbsDeviation = deviation
            }
            val cosineSimilarity = dotProduct / sqrt(referenceNorm * currentNorm)
            _uiState.update {
                it.copy(
                    comparePeer = accelerator,
                    cosineSimilarity = cosineSimilarity,
                    maxAbsDeviation = maxAbsDeviation,
                )
            }
            Timber.i(
                "consistency check done, peer=%s, cosine=%.6f, maxAbsDeviation=%.6f",
                accelerator, cosineSimilarity, maxAbsDeviation,
            )
            return null
        } catch (error: Throwable) {
            Timber.e(error, "native comparison threw")
            return VerifyError.INFERENCE_FAILED
        }
    }

    /**
     * 执行一次基准测试：warmup 若干次后连续推理 N 次并统计分位数。
     *
     * 单次推理波动大，必须看 P50 / P95；注意当前耗时包含
     * Kotlin→JNI 调用与每次 `nativeRun` 内部缓冲分配的开销，
     * 更严肃的纯 native 计时需绑定层支持缓冲复用（另行 SPEC）。
     */
    private fun runBenchmark() {
        if (_uiState.value.isRunning) return
        val accelerator = _uiState.value.accelerator
        _uiState.update {
            it.copy(isRunning = true, benchmark = null, error = null)
        }
        viewModelScope.launch {
            val error = withContext(Dispatchers.Default) { benchmarkPipeline(accelerator) }
            _uiState.update { it.copy(isRunning = false, error = error ?: it.error) }
            if (error != null) {
                _effect.send(VerifyEffect.ShowToast(error.messageRes))
            }
        }
    }

    /**
     * 在后台线程执行基准测试流水线；返回失败原因，成功返回 null。
     *
     * 流程：确保会话 → 准备一次输入 → warmup（不计入）→ 连续计时 N 次 →
     * 排序后取 P50 / P95（就近取整分位），并统计平均与最值。
     */
    private fun benchmarkPipeline(accelerator: Accelerator): VerifyError? {
        try {
            // 1. 确保会话（复用主会话；加速器变化时重编译）。
            if (session == null || !session!!.isValid || sessionAccelerator != accelerator) {
                closeSession()
                val sessionError = compileSession(accelerator)
                if (sessionError != null) return sessionError
            }
            val currentSession = session ?: return VerifyError.INFERENCE_FAILED

            // 2. 输入只准备一次，所有迭代复用同一份张量。
            val input = try {
                prepareInput(appContext)
            } catch (error: Throwable) {
                Timber.e(error, "prepare input for benchmark failed")
                return VerifyError.INPUT_PREPARE_FAILED
            }

            // 3. warmup：让运行时完成页表加载、委托初始化等一次性开销。
            val output = FloatArray(LABEL_COUNT)
            repeat(BENCHMARK_WARMUP) {
                if (!currentSession.run(input, output)) {
                    Timber.w("warmup run returned false")
                    return VerifyError.INFERENCE_FAILED
                }
            }

            // 4. 正式计时：连续 N 次，每次单独计时。
            val samples = LongArray(BENCHMARK_RUNS)
            for (i in samples.indices) {
                val start = System.currentTimeMillis()
                if (!currentSession.run(input, output)) {
                    Timber.w("timed run returned false at %d", i)
                    return VerifyError.INFERENCE_FAILED
                }
                samples[i] = System.currentTimeMillis() - start
            }

            // 5. 统计：就近取整分位（P50 取中位数，P95 暴露长尾）。
            samples.sort()
            val p50 = samples[samples.size / 2]
            val p95 = samples[((samples.size * 95 + 99) / 100).coerceAtMost(samples.lastIndex)]
            val mean = samples.sum() / samples.size
            val result = BenchmarkResult(
                warmupRuns = BENCHMARK_WARMUP,
                runs = samples.size,
                p50Millis = p50,
                p95Millis = p95,
                meanMillis = mean,
                bestMillis = samples.first(),
                worstMillis = samples.last(),
            )
            _uiState.update { it.copy(benchmark = result) }
            Timber.i(
                "benchmark done, accelerator=%s, p50=%d, p95=%d, mean=%d, best=%d, worst=%d",
                accelerator, p50, p95, mean, result.bestMillis, result.worstMillis,
            )
            return null
        } catch (error: Throwable) {
            Timber.e(error, "native benchmark threw")
            return VerifyError.INFERENCE_FAILED
        }
    }

    /** 关闭当前会话并清空会话态（结果一并清空，避免残留旧会话的输出）。 */
    private fun resetSession() {
        if (_uiState.value.isRunning) return
        viewModelScope.launch {
            withContext(Dispatchers.Default) { closeSession() }
            _uiState.update {
                it.copy(
                    hasSession = false,
                    compileMillis = null,
                    signatureCount = null,
                    inputName = null,
                    outputName = null,
                    topLabel = null,
                    topConfidence = null,
                    elapsedMillis = null,
                    comparePeer = null,
                    cosineSimilarity = null,
                    maxAbsDeviation = null,
                    benchmark = null,
                )
            }
        }
    }

    /** 关闭 native 会话句柄并复位内部引用；close 保证幂等，重复调用安全。 */
    private fun closeSession() {
        session?.let { handle ->
            runCatching { handle.close() }
                .onFailure { e -> Timber.w(e, "close session failed") }
        }
        session = null
        sessionAccelerator = null
    }

    /** 关闭 CPU 参考会话并复位内部引用。 */
    private fun closeCpuReferenceSession() {
        cpuReferenceSession?.let { handle ->
            runCatching { handle.close() }
                .onFailure { e -> Timber.w(e, "close cpu reference session failed") }
        }
        cpuReferenceSession = null
    }

    /**
     * 把 assets 里的验证文件释放到缓存目录（已存在则直接复用）。
     *
     * 写入临时文件后原子重命名；任何失败都会清理临时文件并抛出。
     */
    private fun extractAsset(context: Context, name: String): File {
        val out = File(context.cacheDir, name)
        if (out.exists() && out.length() > 0L) return out
        if (out.exists()) out.delete()
        val tmp = File(out.absolutePath + ".tmp")
        try {
            context.assets.open(name).use { input ->
                tmp.outputStream().use { fos -> input.copyTo(fos) }
            }
            if (!tmp.renameTo(out)) {
                throw IllegalStateException("rename asset failed: $name")
            }
            return out
        } catch (error: Throwable) {
            tmp.delete()
            throw error
        }
    }

    /**
     * 解码验证输入图并转成模型输入张量（224×224×3，[-1, 1] 归一化）。
     *
     * 素材固定为 224×224；尺寸不符直接失败（fail-fast），不做隐式缩放。
     */
    private fun prepareInput(context: Context): FloatArray {
        val bitmap = context.assets.open(INPUT_ASSET).use { input ->
            BitmapFactory.decodeStream(input)
                ?: throw IllegalStateException("decode input bitmap returned null")
        }
        val width = bitmap.width
        val height = bitmap.height
        if (width != INPUT_SIZE || height != INPUT_SIZE) {
            bitmap.recycle()
            throw IllegalStateException("unexpected input bitmap size: ${width}x$height")
        }
        return bitmapToTensor(bitmap).also { bitmap.recycle() }
    }

    /** 把 ARGB 位图按 NHWC 顺序转成 RGB float 张量，取值 [-1, 1]。 */
    private fun bitmapToTensor(bitmap: Bitmap): FloatArray {
        val pixels = IntArray(bitmap.width * bitmap.height)
        bitmap.getPixels(pixels, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height)
        val tensor = FloatArray(pixels.size * CHANNELS)
        var i = 0
        for (pixel in pixels) {
            tensor[i++] = ((pixel shr 16 and 0xFF) / 127.5f) - 1f
            tensor[i++] = ((pixel shr 8 and 0xFF) / 127.5f) - 1f
            tensor[i++] = ((pixel and 0xFF) / 127.5f) - 1f
        }
        return tensor
    }

    /** 读取 ImageNet 标签表（每行一个标签）；行数与输出维度不一致时记录英文日志。 */
    private fun loadLabels(context: Context): List<String> {
        val labels = context.assets.open(LABELS_ASSET).bufferedReader().readLines()
        if (labels.size != LABEL_COUNT) {
            Timber.w("labels size mismatch: expected %d, got %d", LABEL_COUNT, labels.size)
        }
        return labels
    }

    /**
     * 取输出向量的 Top-1 下标与置信度。
     *
     * 前提：本模型输出已是 softmax 概率（总和为 1），argmax 位置的值即置信度；
     * 若未来换用输出为 logits 的模型，需在此恢复 softmax 归一化。
     */
    private fun argmaxTop1(values: FloatArray): Pair<Int, Float> {
        var maxIndex = 0
        var maxValue = Float.NEGATIVE_INFINITY
        for (i in values.indices) {
            if (values[i] > maxValue) {
                maxValue = values[i]
                maxIndex = i
            }
        }
        return maxIndex to maxValue
    }

    companion object {
        /** 内置验证模型资源文件名（MobileNet V2，224×224 输入）。 */
        private const val MODEL_ASSET = "mobilenet_v2.tflite"

        /** 验证输入图资源文件名。 */
        private const val INPUT_ASSET = "grace_hopper_224.jpg"

        /** ImageNet 标签表资源文件名。 */
        private const val LABELS_ASSET = "imagenet_labels.txt"

        /** 模型输入边长（像素）。 */
        private const val INPUT_SIZE = 224

        /** 颜色通道数（RGB）。 */
        private const val CHANNELS = 3

        /** 标签数量（与模型输出维度一致；TF1 slim 版为 1001，含 background 类）。 */
        private const val LABEL_COUNT = 1001

        /** 基准测试预热次数（不计入统计）。 */
        private const val BENCHMARK_WARMUP = 5

        /** 基准测试正式计时次数。 */
        private const val BENCHMARK_RUNS = 50
    }
}
