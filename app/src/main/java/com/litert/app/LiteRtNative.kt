package com.litert.app

import android.util.Log

/**
 * Kotlin 侧 LiteRT native 桥接层。
 *
 * 通过 `System.loadLibrary("rustlib")` 加载 Rust 编译出的 `librustlib.so`，
 * 该库内含 LiteRT 推理 JNI 桥；LiteRT 原生运行时（`libLiteRt.so`）亦随包
 * 分发，由其动态链接。
 *
 * 使用约定：所有 native 句柄由 Kotlin 以 [Handle] 持有，用完必须 [Handle.close]。
 */
object LiteRtNative {

    private const val TAG = "LiteRtNative"

    /** 加速器常量，与 Rust 侧 `Hardware` 枚举映射一致。 */
    enum class Accelerator(val nativeId: Int) {
        CPU(0),
        GPU(1),
        NPU(2),
    }

    init {
        System.loadLibrary("rustlib")
    }

    /** 返回 LiteRT 运行时 ABI 版本字符串，例如 "2.4.1"。 */
    external fun nativeVersion(): String

    /**
     * 用模型文件路径编译模型，返回会话句柄；失败返回 0。
     */
    external fun nativeCompileFile(path: String, accelerator: Int): Long

    /**
     * 用模型字节编译模型，返回会话句柄；失败返回 0。
     */
    external fun nativeCompileBytes(bytes: ByteArray, accelerator: Int): Long

    /** 返回模型签名数量。 */
    external fun nativeSignatureCount(handle: Long): Int

    /** 返回默认签名第 [index] 个输入名称。 */
    external fun nativeInputName(handle: Long, index: Int): String

    /** 返回默认签名第 [index] 个输出名称。 */
    external fun nativeOutputName(handle: Long, index: Int): String

    /**
     * 以 float 输入运行一次推理，结果写入 [output]；成功返回 true。
     */
    external fun nativeRun(handle: Long, input: FloatArray, output: FloatArray): Boolean

    /** 创建 SAM 2.1 双模型会话；失败返回 0。 */
    external fun nativeSamCreate(
        encoderPath: String,
        decoderPath: String,
        promptConstPath: String,
        accelerator: Int,
    ): Long

    /** 对整图执行一次 SAM 编码器推理；返回耗时 ms，失败返回 -1。 */
    external fun nativeSamEncode(handle: Long, rgbPath: String): Int

    /**
     * 对单次点击执行 SAM 解码器推理，二值掩码写入 [maskOut]（256×256，0.0/1.0）；
     * 返回耗时 ms，失败返回 -1。
     */
    external fun nativeSamDecode(handle: Long, x: Float, y: Float, maskOut: FloatArray): Int

    /** 释放 SAM 会话句柄。 */
    external fun nativeSamClose(handle: Long)

    /** 释放会话句柄。 */
    external fun nativeClose(handle: Long)

    /**
     * 已编译模型会话的 Kotlin 包装，保证句柄只释放一次。
     *
     * [closed] 守卫使 [close] 幂等，避免重复 close 导致 Rust 侧 double-free；
     * close 之后 [isValid] 变为 false，后续 [run] 不再触碰 native 句柄。
     */
    class Handle internal constructor(private val raw: Long) : AutoCloseable {

        private var closed = false

        val isValid: Boolean get() = !closed && raw != 0L

        val signatureCount: Int
            get() = if (!isValid) 0 else nativeSignatureCount(raw)

        fun inputName(index: Int): String = if (!isValid) "" else nativeInputName(raw, index)

        fun outputName(index: Int): String = if (!isValid) "" else nativeOutputName(raw, index)

        fun run(input: FloatArray, output: FloatArray): Boolean =
            isValid && nativeRun(raw, input, output)

        override fun close() {
            if (!closed && raw != 0L) {
                closed = true
                nativeClose(raw)
            }
        }
    }

    /**
     * 从文件编译模型，返回可关闭的会话；失败返回 null。
     */
    fun compileFromFile(path: String, accelerator: Accelerator = Accelerator.CPU): Handle? {
        val handle = nativeCompileFile(path, accelerator.nativeId)
        Log.d(TAG, "compileFromFile path=$path handle=$handle")
        return if (handle != 0L) Handle(handle) else null
    }

    /**
     * 从字节编译模型，返回可关闭的会话；失败返回 null。
     */
    fun compileFromBytes(bytes: ByteArray, accelerator: Accelerator = Accelerator.CPU): Handle? {
        val handle = nativeCompileBytes(bytes, accelerator.nativeId)
        Log.d(TAG, "compileFromBytes size=${bytes.size} handle=$handle")
        return if (handle != 0L) Handle(handle) else null
    }

    /**
     * SAM 2.1 双模型会话的 Kotlin 包装，保证句柄只释放一次（与 [Handle] 同款语义）。
     *
     * 编码器每图执行一次（[encode]），解码器每次点击执行一次（[decode]）；
     * 掩码经 IoU argmax 择优 + 阈值化后已变为 0.0/1.0 二值。
     */
    class SamHandle internal constructor(private val raw: Long) : AutoCloseable {

        private var closed = false

        val isValid: Boolean get() = !closed && raw != 0L

        /**
         * 对整图执行一次编码器推理；[rgbPath] 指向 1024×1024 RGB888
         * 原始图像（HWC 行主序）。返回耗时 ms，失败返回 -1。
         */
        fun encode(rgbPath: String): Int =
            if (!isValid) -1 else nativeSamEncode(raw, rgbPath)

        /**
         * 对单次点击执行解码器推理；[mask] 长度必须为 [MASK_ELEMENT_COUNT]。
         * 返回耗时 ms，失败返回 -1。
         */
        fun decode(x: Float, y: Float, mask: FloatArray): Int =
            if (!isValid) -1 else nativeSamDecode(raw, x, y, mask)

        override fun close() {
            if (!closed && raw != 0L) {
                closed = true
                nativeSamClose(raw)
            }
        }

        companion object {
            /** 二值掩码元素数（256×256）。 */
            const val MASK_ELEMENT_COUNT: Int = 256 * 256
        }
    }

    /**
     * 加载并编译 SAM 2.1 编码器 / 解码器，创建双模型会话；失败返回 null。
     *
     * 编译耗时（尤其 GPU）随模型体积增长，必须在后台线程调用。
     */
    fun createSamSession(
        encoderPath: String,
        decoderPath: String,
        promptConstPath: String,
        accelerator: Accelerator,
    ): SamHandle? {
        val handle = nativeSamCreate(encoderPath, decoderPath, promptConstPath, accelerator.nativeId)
        Log.d(TAG, "createSamSession encoder=$encoderPath handle=$handle")
        return if (handle != 0L) SamHandle(handle) else null
    }
}
