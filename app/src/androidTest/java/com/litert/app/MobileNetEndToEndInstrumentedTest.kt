package com.litert.app

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * 使用真实开源模型 MobileNetV2（ImageNet 1000 类）做端到端分类验证。
 *
 * 测试图 grace_hopper_224.jpg 的已知正确答案是 "military uniform"，
 * 若推理链路正确，top-3 中应包含该类别。
 */
@RunWith(AndroidJUnit4::class)
class MobileNetEndToEndInstrumentedTest {

    private val context = InstrumentationRegistry.getInstrumentation().context

    /** 将 Bitmap 缩放到 224x224 并归一化为 NCHW 无关的 NHWC float 数组，公式 (p-127.5)/127.5。 */
    private fun preprocess(bitmap: Bitmap): FloatArray {
        val size = 224
        val scaled = Bitmap.createScaledBitmap(bitmap, size, size, true)
        val out = FloatArray(size * size * 3)
        val pixels = IntArray(size * size)
        scaled.getPixels(pixels, 0, size, 0, 0, size, size)
        var i = 0
        for (p in pixels) {
            out[i++] = (((p shr 16) and 0xFF) - 127.5f) / 127.5f
            out[i++] = (((p shr 8) and 0xFF) - 127.5f) / 127.5f
            out[i++] = ((p and 0xFF) - 127.5f) / 127.5f
        }
        return out
    }

    @Test
    fun classifyGraceHopperAsMilitaryUniform() {
        val bytes = context.assets.open("mobilenet_v2.tflite").use { it.readBytes() }
        val bitmap = context.assets.open("grace_hopper_224.jpg").use {
            BitmapFactory.decodeStream(it)
        }
        assertNotNull("failed to decode test image", bitmap)

        val handle = LiteRtNative.compileFromBytes(bytes, LiteRtNative.Accelerator.CPU)
        assertNotNull("model should compile", handle)
        handle!!.use { h ->
            val input = preprocess(bitmap!!)
            val output = FloatArray(1001)
            assertTrue("inference should succeed", h.run(input, output))

            // 找 top-3 类别索引
            val topK = output.withIndex()
                .sortedByDescending { it.value }
                .take(3)
                .map { it.index }
            val labels = context.assets.open("imagenet_labels.txt")
                .bufferedReader().use { it.readLines() }
            val topLabels = topK.map { idx ->
                // 输出维度 1001，index 0 为背景类，labels 从 index 1 开始对应
                if (idx == 0) "background" else labels.getOrElse(idx - 1) { "?" }
            }
            println("Top-3: $topLabels")

            assertTrue(
                "top-3 should contain 'military uniform', got $topLabels",
                topLabels.any { it.contains("military uniform", ignoreCase = true) },
            )
        }
    }

    /** 在 GPU 加速器上运行同一模型，并与 CPU 结果做一致性对比。 */
    @Test
    fun classifyOnGpuMatchesCpu() {
        val bytes = context.assets.open("mobilenet_v2.tflite").use { it.readBytes() }
        val bitmap = context.assets.open("grace_hopper_224.jpg").use {
            BitmapFactory.decodeStream(it)
        }
        assertNotNull("failed to decode test image", bitmap)
        val input = preprocess(bitmap!!)
        val labels = context.assets.open("imagenet_labels.txt")
            .bufferedReader().use { it.readLines() }

        fun runOn(accel: LiteRtNative.Accelerator): FloatArray? {
            val handle = LiteRtNative.compileFromBytes(bytes, accel) ?: return null
            return handle.use { h ->
                val output = FloatArray(1001)
                if (h.run(input, output)) output else null
            }
        }

        val cpuOut = runOn(LiteRtNative.Accelerator.CPU)
        assertNotNull("CPU inference should succeed", cpuOut)

        val gpuOut = runOn(LiteRtNative.Accelerator.GPU)
        if (gpuOut == null) {
            // 设备无可用 GPU 加速器时，运行时自动回退 CPU；此处记录并跳过对比。
            println("GPU accelerator unavailable on this device; skipping GPU comparison")
            return
        }

        val cpuTop = cpuOut!!.withIndex().maxByOrNull { it.value }!!.index
        val gpuTop = gpuOut.withIndex().maxByOrNull { it.value }!!.index
        val cpuLabel = if (cpuTop == 0) "background" else labels.getOrElse(cpuTop - 1) { "?" }
        val gpuLabel = if (gpuTop == 0) "background" else labels.getOrElse(gpuTop - 1) { "?" }
        println("CPU top-1: $cpuLabel (idx=$cpuTop); GPU top-1: $gpuLabel (idx=$gpuTop)")

        assertTrue(
            "GPU top-1 should match CPU top-1, cpu=$cpuLabel gpu=$gpuLabel",
            cpuTop == gpuTop,
        )

        // 逐元素比较，允许浮点误差
        var maxDiff = 0f
        for (i in cpuOut.indices) {
            val d = kotlin.math.abs(cpuOut[i] - gpuOut[i])
            if (d > maxDiff) maxDiff = d
        }
        // GPU 后端常以 FP16 计算，逐元素误差较 CPU 更大，阈值放宽到 5e-2。
        println("Max abs diff CPU vs GPU: $maxDiff")
        assertTrue("CPU/GPU outputs diverge too much (maxDiff=$maxDiff)", maxDiff < 5e-2f)
    }
}
