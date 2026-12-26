package com.litert.app

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * 在真机上验证 Rust JNI 桥接层：库加载、运行时版本、模型编译与推理。
 */
@RunWith(AndroidJUnit4::class)
class LiteRtNativeInstrumentedTest {

    // androidTest 的 assets 打包在测试 APK 中，需通过测试上下文读取。
    private val context = InstrumentationRegistry.getInstrumentation().context

    @Test
    fun runtimeVersionIsReported() {
        val version = LiteRtNative.nativeVersion()
        assertTrue("version should look like x.y.z, got $version", version.contains('.'))
    }

    @Test
    fun compileBundledModelAndInspectSignatures() {
        val bytes = context.assets.open("add_simple.tflite").use { it.readBytes() }
        val handle = LiteRtNative.compileFromBytes(bytes, LiteRtNative.Accelerator.CPU)
        assertNotNull("model should compile", handle)
        handle!!.use { h ->
            assertTrue("handle should be valid", h.isValid)
            assertTrue("should expose at least one signature", h.signatureCount >= 1)
            val inputName = h.inputName(0)
            val outputName = h.outputName(0)
            assertTrue("input name should not be empty", inputName.isNotEmpty())
            assertTrue("output name should not be empty", outputName.isNotEmpty())
        }
    }

    @Test
    fun runSimpleAddModel() {
        val bytes = context.assets.open("add_simple.tflite").use { it.readBytes() }
        val handle = LiteRtNative.compileFromBytes(bytes, LiteRtNative.Accelerator.CPU)
        assertNotNull("model should compile", handle)
        handle!!.use { h ->
            val input = floatArrayOf(1f, 2f, 3f, 4f)
            val output = FloatArray(input.size)
            val ok = h.run(input, output)
            assertTrue("inference should succeed", ok)
            for (v in output) {
                assertFalse("output should be finite, got $v", v.isNaN() || v.isInfinite())
            }
        }
    }
}
