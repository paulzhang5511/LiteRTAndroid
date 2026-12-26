plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

// ---- Rust / LiteRT 原生库构建 ----
// 通过 cargo-ndk 构建 rustlib 根 crate（LiteRT 推理 JNI 桥，
// LiteRT 绑定来自 rustlib/litert-android 子 crate），
// 并把生成的 librustlib.so 与预编译的 libLiteRt.so 一起放入 jniLibs，
// 供 System.loadLibrary("rustlib") 加载。
val rustLibDir = rootProject.file("rustlib")
val litertCrateDir = rootProject.file("rustlib/litert-android")
// LiteRT 预编译运行时（libLiteRt.so + GPU 加速器插件）位于发布 crate 内
val rustPrebuiltDir = rootProject.file("rustlib/litert-android/prebuilt")
val rustCargoOutDir = layout.buildDirectory.dir("rustJniLibs/cargo").get().asFile
val rustJniLibsDir = layout.buildDirectory.dir("rustJniLibs/lib").get().asFile

// Android ABI -> prebuilt 子目录（仅支持 64 位 ABI）
val abiToPrebuilt = mapOf(
    "arm64-v8a" to "android_arm64",
    "x86_64" to "android_x86_64",
)

val buildRustLib = tasks.register("buildRustLib") {
    group = "rust"
    description = "Build the rustlib cdylib (LiteRT JNI bridge) and stage it into jniLibs."
    // 通过 ProcessBuilder 调用 cargo-ndk，无法随配置缓存序列化
    notCompatibleWithConfigurationCache("invokes cargo-ndk via ProcessBuilder")
    // 声明 Rust 源码目录为输入：否则 Gradle 只看 outputs 是否变化，
    // 源码更新而产物目录未变时会被误判 UP-TO-DATE，打进旧 .so。
    inputs.dir(rootProject.file("rustlib/src"))
    inputs.dir(litertCrateDir)
    inputs.files(
        rootProject.file("rustlib/Cargo.toml"),
        litertCrateDir.resolve("Cargo.toml"),
    )
    outputs.dir(rustJniLibsDir)
    doLast {
        // 解析 NDK 路径：优先环境变量，其次 local.properties 的 sdk.dir + ndk/<version>。
        val ndkDir = System.getenv("ANDROID_NDK_HOME")
            ?: System.getenv("ANDROID_NDK_ROOT")
            ?: run {
                val localProps = rootProject.file("local.properties")
                val sdkDir = if (localProps.exists()) {
                    localProps.readLines()
                        .firstOrNull { it.startsWith("sdk.dir=") }
                        ?.substringAfter("sdk.dir=")
                        ?.replace("\\\\", "\\")
                } else null
                if (sdkDir != null) {
                    File(sdkDir, "ndk/30.0.16248370").absolutePath
                } else {
                    throw GradleException("未找到 NDK，请设置 ANDROID_NDK_HOME 或在 local.properties 配置 sdk.dir")
                }
            }
        // 单个 Rust cdylib：
        // - rustlib：LiteRT 推理 JNI 桥（经 litert-android 子 crate
        //   静态链接 LiteRT 安全绑定），产物 librustlib.so。
        val crate = Triple(rustLibDir, listOf("build", "--release"), "librustlib.so")
        for ((abi, prebuilt) in abiToPrebuilt) {
            val cmd = listOf(
                "cargo", "ndk",
                "-t", abi,
                "-P", "29",
                "-o", rustCargoOutDir.absolutePath,
            ) + crate.second
            logger.lifecycle("构建 Rust（${crate.first.name}，$abi）：${cmd.joinToString(" ")}")
            val proc = ProcessBuilder(cmd)
                .directory(crate.first)
                .redirectErrorStream(true)
                .apply {
                    environment()["ANDROID_NDK_HOME"] = ndkDir
                    environment()["ANDROID_NDK_ROOT"] = ndkDir
                }
                .start()
            proc.inputStream.bufferedReader().forEachLine { logger.lifecycle(it) }
            val code = proc.waitFor()
            if (code != 0) {
                throw GradleException("cargo ndk 构建失败（${crate.first.name}，$abi，退出码 $code）")
            }
            val dstDir = File(rustJniLibsDir, abi)
            dstDir.mkdirs()
            val rustLib = File(rustCargoOutDir, "$abi/${crate.third}")
            if (!rustLib.exists()) {
                throw GradleException("缺少 Rust 产物：${rustLib.absolutePath}")
            }
            rustLib.copyTo(File(dstDir, crate.third), overwrite = true)
            // 拷贝预编译的 LiteRT 运行时（librustlib.so 动态链接它）
            val runtime = File(rustPrebuiltDir, "$prebuilt/libLiteRt.so")
            if (!runtime.exists()) {
                throw GradleException("缺少 LiteRT 预编译库：${runtime.absolutePath}")
            }
            runtime.copyTo(File(dstDir, "libLiteRt.so"), overwrite = true)
            // 拷贝 GPU 加速器插件（若存在）。运行时会在创建环境时按需动态加载，
            // 缺失时自动回退到 CPU，因此这里做可选拷贝。
            for (gpuLib in listOf("libLiteRtClGlAccelerator.so", "libLiteRtWebGpuAccelerator.so")) {
                val gpuSrc = File(rustPrebuiltDir, "$prebuilt/$gpuLib")
                if (gpuSrc.exists()) {
                    gpuSrc.copyTo(File(dstDir, gpuLib), overwrite = true)
                }
            }
        }
    }
}

android {
    namespace = "com.litert.app"
    compileSdk {
        version = release(37) {
            minorApiLevel = 2
        }
    }
    // 与 AGENTS.md 中约定的 NDK 版本保持一致
    ndkVersion = "30.0.16248370"

    defaultConfig {
        // 唯一发布包名（与 namespace 解耦，Kotlin 源码包名保持不变）。
        applicationId = "com.cutoutstudio.app"
        minSdk = 29
        targetSdk = 37
        versionCode = 1
        versionName = "1.0.0"

        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"

        // 仅打包 64 位 ABI，与 Rust / LiteRT 预编译库保持一致
        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
    }

    sourceSets {
        getByName("main") {
            jniLibs.directories.add(rustJniLibsDir.absolutePath)
        }
    }

    buildTypes {
        release {
            optimization {
                enable = true
                packageScope = setOf("androidx.**", "kotlin.**", "kotlinx.**")
            }
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_11
        targetCompatibility = JavaVersion.VERSION_11
    }
    buildFeatures {
        compose = true
        buildConfig = true
    }
}

tasks.named("preBuild").configure {
    dependsOn(buildRustLib)
}

dependencies {
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.material.icons.extended)
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.lifecycle.viewmodel.compose)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    implementation(libs.timber)
    testImplementation(libs.junit)
    testImplementation(libs.kotlinx.coroutines.test)
    testImplementation(libs.robolectric)
    androidTestImplementation(platform(libs.androidx.compose.bom))
    androidTestImplementation(libs.androidx.compose.ui.test.junit4)
    androidTestImplementation(libs.androidx.espresso.core)
    androidTestImplementation(libs.androidx.junit)
    debugImplementation(libs.androidx.compose.ui.test.manifest)
    debugImplementation(libs.androidx.compose.ui.tooling)
}
