package com.litert.app

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * LiteRT 端到端 instrumented 测试。
 *
 * 覆盖完整的验证链路：模型释放 → 编译（文件 / 字节两种入口）→
 * 签名自省 → 推理 → 结果断言，以及会话关闭与重复关闭的幂等性。
 *
 * 需要在真机或模拟器上执行：`./gradlew connectedDebugAndroidTest`。
 */
@RunWith(AndroidJUnit4::class)
class LiteRtInstrumentedTest {

    private val targetContext
        get() = InstrumentationRegistry.getInstrumentation().targetContext

    @Test
    fun nativeVersionReportsRuntimeAbi() {
        val version = LiteRtNative.nativeVersion()
        assertTrue("native version is blank", version.isNotBlank())
        assertTrue("native version is unknown: $version", !version.equals("unknown", ignoreCase = true))
    }

    @Test
    fun compileFromFileIntrospectsAndRunsInference() {
        val modelFile = extractAsset(MODEL_ASSET)
        LiteRtNative.compileFromFile(modelFile.absolutePath, LiteRtNative.Accelerator.CPU).use { session ->
            assertTrue("compile returned null handle", session != null)
            session!!

            // 签名自省：MobileNet V2 单签名，输入输出名必须可读。
            assertTrue("signature count should be >= 1", session.signatureCount >= 1)
            assertTrue("input name is blank", session.inputName(0).isNotBlank())
            assertTrue("output name is blank", session.outputName(0).isNotBlank())

            // 端到端推理：grace_hopper 输入的经典预期 Top-1 是 military uniform。
            val input = prepareInput()
            val output = FloatArray(LABEL_COUNT)
            assertTrue("native run returned false", session.run(input, output))

            // 本模型输出已是 softmax 概率（实测总和为 1），argmax 即 Top-1。
            val (topIndex, confidence) = argmaxTop1(output)
            val labels = loadLabels()
            // 诊断输出：原始 top-5 值,便于排查预处理 / 归一化问题。
            output.withIndex()
                .sortedByDescending { it.value }
                .take(5)
                .forEach { (idx, value) ->
                    println("Top5 raw: idx=$idx value=$value label=${labels.getOrNull(idx)}")
                }
            println("Output stats: min=${output.minOrNull()} max=${output.maxOrNull()} sum=${output.sum()}")
            val topLabel = labels.getOrNull(topIndex)
            assertEquals(
                "unexpected top-1 label, preprocessing convention may be wrong",
                "military uniform",
                topLabel,
            )
            assertTrue("top-1 confidence too low: $confidence", confidence > 0.5f)
        }
    }

    @Test
    fun compileFromBytesBuildsUsableSession() {
        val modelBytes = targetContext.assets.open(MODEL_ASSET).use { it.readBytes() }
        LiteRtNative.compileFromBytes(modelBytes, LiteRtNative.Accelerator.CPU).use { session ->
            assertTrue("compile from bytes returned null handle", session != null)
            session!!

            val input = prepareInput()
            val output = FloatArray(LABEL_COUNT)
            assertTrue("native run returned false", session.run(input, output))
            assertTrue(
                "output contains non-finite values",
                output.all { it.isFinite() },
            )
        }
    }

    @Test
    fun closeIsIdempotentAndInvalidatesHandle() {
        val modelFile = extractAsset(MODEL_ASSET)
        val session = LiteRtNative.compileFromFile(modelFile.absolutePath, LiteRtNative.Accelerator.CPU)
        assertTrue("compile returned null handle", session != null)
        session!!.apply {
            close()
            // 重复 close 必须安全（不得触发 native double-free），
            // 且关闭后句柄失效，run 不再触碰底层内存。
            close()
            assertTrue("handle should be invalid after close", !isValid)
            assertTrue("run should fail after close", !run(FloatArray(0), FloatArray(0)))
        }
    }

    // ---- 测试辅助 ----

    /** 把 assets 中的验证文件释放到缓存目录（已存在则直接复用）。 */
    private fun extractAsset(name: String): java.io.File {
        val out = java.io.File(targetContext.cacheDir, name)
        if (out.exists() && out.length() > 0L) return out
        targetContext.assets.open(name).use { input ->
            out.outputStream().use { fos -> input.copyTo(fos) }
        }
        return out
    }

    /**
     * 解码 grace_hopper 输入并转成 224×224×3 NHWC float 张量，[-1, 1] 归一化。
     *
     * 与 VerifyViewModel 的预处理约定保持一致；素材固定 224×224，不做隐式缩放。
     */
    private fun prepareInput(): FloatArray {
        val bitmap = targetContext.assets.open(INPUT_ASSET).use { input ->
            BitmapFactory.decodeStream(input)
                ?: throw IllegalStateException("decode input bitmap returned null")
        }
        assertEquals("unexpected input bitmap width", INPUT_SIZE, bitmap.width)
        assertEquals("unexpected input bitmap height", INPUT_SIZE, bitmap.height)
        val pixels = IntArray(bitmap.width * bitmap.height)
        bitmap.getPixels(pixels, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height)
        bitmap.recycle()
        val tensor = FloatArray(pixels.size * CHANNELS)
        var i = 0
        for (pixel in pixels) {
            tensor[i++] = ((pixel shr 16 and 0xFF) / 127.5f) - 1f
            tensor[i++] = ((pixel shr 8 and 0xFF) / 127.5f) - 1f
            tensor[i++] = ((pixel and 0xFF) / 127.5f) - 1f
        }
        return tensor
    }

    /** 读取 ImageNet 标签表（每行一个标签）。 */
    private fun loadLabels(): List<String> =
        targetContext.assets.open(LABELS_ASSET).bufferedReader().readLines()

    /**
     * 取输出向量的 Top-1 下标与置信度。
     *
     * 前提：本模型输出已是 softmax 概率（总和为 1），argmax 位置的值即置信度。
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
    }
}
