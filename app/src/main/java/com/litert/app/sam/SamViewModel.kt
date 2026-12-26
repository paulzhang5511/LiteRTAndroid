package com.litert.app.sam

import android.app.Application
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.PointF
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.litert.app.LiteRtNative
import com.litert.app.R
import com.litert.app.sam.SamContract.UiEffect
import com.litert.app.sam.SamContract.UiIntent
import com.litert.app.sam.SamContract.UiState
import com.litert.app.verify.Accelerator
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

/**
 * 「SAM 演示」页的 ViewModel。
 *
 * 职责：
 * - 加载 assets 中的演示图并缩放到 1024×1024 模型输入空间；
 * - 创建 SAM 2.1 双模型会话（编码器 + 解码器），切换加速器时重建；
 * - 「编码整图」：把演示图写成 RGB888 原始文件，交 native 完成归一化与编码；
 * - 「点击分割」：把点击坐标换算到模型空间，执行解码并把二值掩码回写 UiState；
 * - 会话句柄随 ViewModel 生命周期释放，保证只 close 一次。
 */
class SamViewModel(application: Application) : AndroidViewModel(application) {

    private val _uiState = MutableStateFlow(UiState())
    val uiState: StateFlow<UiState> = _uiState

    private val _effect = Channel<UiEffect>(Channel.BUFFERED)
    val effect: Flow<UiEffect> = _effect.receiveAsFlow()

    private val appContext: Context
        get() = getApplication<Application>()

    /** 当前持有的 SAM 会话句柄；null 表示尚未创建。 */
    private var session: LiteRtNative.SamHandle? = null

    /** 当前会话创建时使用的加速器；与选择不一致时需要重建。 */
    private var sessionAccelerator: Accelerator? = null

    init {
        loadImage()
    }

    override fun onCleared() {
        // ViewModel 销毁时同步释放 native 会话；close 保证幂等。
        runCatching { session?.close() }
            .onFailure { e -> Timber.w(e, "close sam session on cleared failed") }
        session = null
        sessionAccelerator = null
        super.onCleared()
    }

    fun onIntent(intent: UiIntent) {
        when (intent) {
            is UiIntent.SelectAccelerator ->
                _uiState.update { it.copy(accelerator = intent.accelerator) }

            UiIntent.Encode -> encode()

            is UiIntent.Tap -> decode(intent.x, intent.y)

            UiIntent.Reset -> reset()
        }
    }

    /** 加载 assets 演示图并缩放到模型输入空间（1024×1024）。 */
    private fun loadImage() {
        viewModelScope.launch {
            val bitmap = withContext(Dispatchers.Default) {
                try {
                    appContext.assets.open(SAMPLE_ASSET).use { input ->
                        BitmapFactory.decodeStream(input)
                    }?.let { source ->
                        Bitmap.createScaledBitmap(source, MODEL_SPACE, MODEL_SPACE, true)
                    }
                } catch (error: Throwable) {
                    Timber.e(error, "decode sample image failed")
                    null
                }
            }
            _uiState.update {
                if (bitmap == null) {
                    it.copy(error = SamContract.SamError.IMAGE_LOAD_FAILED)
                } else {
                    it.copy(imageBitmap = bitmap)
                }
            }
        }
    }

    /** 创建会话并对整图执行一次编码器推理。 */
    private fun encode() {
        if (_uiState.value.isRunning) return
        val accelerator = _uiState.value.accelerator
        _uiState.update {
            it.copy(
                isRunning = true,
                encoded = false,
                encodeMillis = null,
                tapPoint = null,
                mask = null,
                decodeMillis = null,
                maskRatio = null,
                error = null,
            )
        }
        viewModelScope.launch {
            val error = withContext(Dispatchers.Default) { encodePipeline(accelerator) }
            _uiState.update { it.copy(isRunning = false, error = error ?: it.error) }
            if (error != null) {
                _effect.send(UiEffect.ShowToast(error.messageRes))
            }
        }
    }

    /**
     * 在后台线程执行编码流水线；返回失败原因，成功返回 null。
     *
     * 必要时（首次 / 加速器变化）先重建会话，再把演示图写成 RGB888
     * 原始文件（大数组不跨 JNI，按路径传递）并执行编码器推理。
     */
    private fun encodePipeline(accelerator: Accelerator): SamContract.SamError? {
        try {
            // 1. 会话复用：句柄仍有效且加速器一致时跳过重建。
            if (session == null || !session!!.isValid || sessionAccelerator != accelerator) {
                closeSession()
                val sessionError = createSession(accelerator)
                if (sessionError != null) return sessionError
            }
            val currentSession = session ?: return SamContract.SamError.SESSION_CREATE_FAILED
            val bitmap = _uiState.value.imageBitmap
                ?: return SamContract.SamError.IMAGE_LOAD_FAILED

            // 2. 演示图 → 1024×1024 RGB888 原始文件（HWC 行主序）。
            val rgbFile = try {
                writeRgb888(bitmap)
            } catch (error: Throwable) {
                Timber.e(error, "write rgb888 image failed")
                return SamContract.SamError.ENCODE_FAILED
            }

            // 3. 编码器推理（native 侧完成 ImageNet 归一化与 NCHW 排布）。
            val encodeMillis = currentSession.encode(rgbFile.absolutePath)
            if (encodeMillis < 0) {
                Timber.w("sam encode returned %d", encodeMillis)
                return SamContract.SamError.ENCODE_FAILED
            }
            _uiState.update { it.copy(encoded = true, encodeMillis = encodeMillis.toLong()) }
            Timber.i(
                "sam encode done, accelerator=%s, encodeMillis=%d",
                accelerator, encodeMillis,
            )
            return null
        } catch (error: Throwable) {
            Timber.e(error, "sam encode threw")
            return SamContract.SamError.ENCODE_FAILED
        }
    }

    /** 对一次点击执行解码器推理（未编码时先提示）。 */
    private fun decode(x: Float, y: Float) {
        val state = _uiState.value
        if (state.isRunning) return
        if (!state.encoded) {
            viewModelScope.launch {
                _effect.send(UiEffect.ShowToast(R.string.sam_hint_encode_first))
            }
            return
        }
        _uiState.update { it.copy(isRunning = true, error = null) }
        viewModelScope.launch {
            val error = withContext(Dispatchers.Default) { decodePipeline(x, y) }
            _uiState.update { it.copy(isRunning = false, error = error ?: it.error) }
            if (error != null) {
                _effect.send(UiEffect.ShowToast(error.messageRes))
            }
        }
    }

    /**
     * 在后台线程执行解码流水线；返回失败原因，成功返回 null。
     *
     * native 侧完成点提示编码、三候选择优与阈值化，
     * 这里只负责把 65536 个 0.0/1.0 元素统计成覆盖率。
     */
    private fun decodePipeline(x: Float, y: Float): SamContract.SamError? {
        try {
            val currentSession = session ?: return SamContract.SamError.SESSION_CREATE_FAILED
            val mask = FloatArray(MASK_ELEMENT_COUNT)
            val decodeMillis = currentSession.decode(x, y, mask)
            if (decodeMillis < 0) {
                Timber.w("sam decode returned %d", decodeMillis)
                return SamContract.SamError.DECODE_FAILED
            }
            val ratio = mask.count { it > 0.5f }.toFloat() / MASK_ELEMENT_COUNT
            _uiState.update {
                it.copy(
                    tapPoint = PointF(x, y),
                    mask = mask,
                    decodeMillis = decodeMillis.toLong(),
                    maskRatio = ratio,
                )
            }
            Timber.i(
                "sam decode done, point=(%.1f, %.1f), decodeMillis=%d, maskRatio=%.4f",
                x, y, decodeMillis, ratio,
            )
            return null
        } catch (error: Throwable) {
            Timber.e(error, "sam decode threw")
            return SamContract.SamError.DECODE_FAILED
        }
    }

    /** 释放会话并清空全部结果。 */
    private fun reset() {
        if (_uiState.value.isRunning) return
        viewModelScope.launch {
            withContext(Dispatchers.Default) { closeSession() }
            _uiState.update {
                it.copy(
                    hasSession = false,
                    createMillis = null,
                    encoded = false,
                    encodeMillis = null,
                    tapPoint = null,
                    mask = null,
                    decodeMillis = null,
                    maskRatio = null,
                    error = null,
                )
            }
        }
    }

    /** 创建双模型会话并回写耗时；返回失败原因，成功返回 null。 */
    private fun createSession(accelerator: Accelerator): SamContract.SamError? {
        val encoderFile = try {
            extractAsset(ENCODER_ASSET)
        } catch (error: Throwable) {
            Timber.e(error, "extract encoder model failed")
            return SamContract.SamError.SESSION_CREATE_FAILED
        }
        val decoderFile = try {
            extractAsset(DECODER_ASSET)
        } catch (error: Throwable) {
            Timber.e(error, "extract decoder model failed")
            return SamContract.SamError.SESSION_CREATE_FAILED
        }
        val constFile = try {
            extractAsset(CONST_ASSET)
        } catch (error: Throwable) {
            Timber.e(error, "extract prompt const file failed")
            return SamContract.SamError.SESSION_CREATE_FAILED
        }
        val nativeAccelerator = when (accelerator) {
            Accelerator.CPU -> LiteRtNative.Accelerator.CPU
            Accelerator.GPU -> LiteRtNative.Accelerator.GPU
            Accelerator.NPU -> LiteRtNative.Accelerator.NPU
        }
        val createStart = System.currentTimeMillis()
        val handle = LiteRtNative.createSamSession(
            encoderFile.absolutePath,
            decoderFile.absolutePath,
            constFile.absolutePath,
            nativeAccelerator,
        )
        val createMillis = System.currentTimeMillis() - createStart
        if (handle == null) {
            // 具体失败原因已在 native 侧记录（log::error!），这里只映射文案。
            Timber.w("create sam session returned null, accelerator=%s", accelerator)
            return SamContract.SamError.SESSION_CREATE_FAILED
        }
        session = handle
        sessionAccelerator = accelerator
        _uiState.update { it.copy(hasSession = true, createMillis = createMillis) }
        Timber.i(
            "sam session created, accelerator=%s, createMillis=%d",
            accelerator, createMillis,
        )
        return null
    }

    /** 关闭 SAM 会话句柄并复位内部引用；close 保证幂等。 */
    private fun closeSession() {
        session?.let { handle ->
            runCatching { handle.close() }
                .onFailure { e -> Timber.w(e, "close sam session failed") }
        }
        session = null
        sessionAccelerator = null
    }

    /** 把 1024×1024 位图写成 RGB888 原始文件（HWC 行主序），供 native 编码。 */
    private fun writeRgb888(bitmap: Bitmap): File {
        val plane = MODEL_SPACE * MODEL_SPACE
        val pixels = IntArray(plane)
        bitmap.getPixels(pixels, 0, MODEL_SPACE, 0, 0, MODEL_SPACE, MODEL_SPACE)
        val bytes = ByteArray(plane * 3)
        var i = 0
        for (pixel in pixels) {
            bytes[i++] = (pixel shr 16).toByte()
            bytes[i++] = (pixel shr 8).toByte()
            bytes[i++] = pixel.toByte()
        }
        val out = File(appContext.cacheDir, RGB_FILE)
        val tmp = File(out.absolutePath + ".tmp")
        try {
            tmp.writeBytes(bytes)
            if (!tmp.renameTo(out)) {
                throw IllegalStateException("rename rgb image failed")
            }
            return out
        } catch (error: Throwable) {
            tmp.delete()
            throw error
        }
    }

    /**
     * 把 assets 里的 SAM 模型 / 常量文件释放到缓存目录（已存在则复用）。
     *
     * 写入临时文件后原子重命名；任何失败都会清理临时文件并抛出。
     */
    private fun extractAsset(name: String): File {
        val out = File(appContext.cacheDir, name)
        if (out.exists() && out.length() > 0L) return out
        if (out.exists()) out.delete()
        // assets 名带子目录（sam/…），缓存目录下需先建父目录再写临时文件。
        val parent = out.parentFile
        if (parent != null && !parent.exists() && !parent.mkdirs()) {
            throw IllegalStateException("create cache dir failed: ${parent.absolutePath}")
        }
        val tmp = File(out.absolutePath + ".tmp")
        try {
            appContext.assets.open(name).use { input ->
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

    private companion object {
        /** assets 下的编码器模型（约 80MB，首次提取耗时较长）。 */
        private const val ENCODER_ASSET = "sam/sam2_tiny_image_encoder_v2_fp16.tflite"

        /** assets 下的解码器模型。 */
        private const val DECODER_ASSET = "sam/sam2_tiny_mask_decoder_v2_fp16.tflite"

        /** assets 下的点提示编码常量（768 个小端 float32）。 */
        private const val CONST_ASSET = "sam/prompt_encode_const.bin"

        /** assets 下的演示图。 */
        private const val SAMPLE_ASSET = "sam/sample.png"

        /** 缓存目录里的 RGB888 原始图像名。 */
        private const val RGB_FILE = "sam_rgb888.bin"

        /** 模型输入空间边长（正方形）。 */
        private const val MODEL_SPACE = SamContract.MODEL_SPACE

        /** 二值掩码元素数（256×256），与 native 侧一致。 */
        private const val MASK_ELEMENT_COUNT = LiteRtNative.SamHandle.MASK_ELEMENT_COUNT
    }
}
