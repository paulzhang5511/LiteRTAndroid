# LiteRTAndroid

Android 端侧 LiteRT 推理验证工程，技术栈为 **Jetpack Compose + ViewModel + JNI + Rust**。

## 功能

- **LiteRT 验证页**：MobileNet V2 分类、CPU/GPU/NPU 切换、CPU 结果一致性对比、P50/P95 基准测试和会话重建。
- **SAM 2.1 演示页**：整图编码一次，点击目标后解码并展示分割掩码。
- **Rust Native 层**：JNI 桥接、SAM 推理管线、LiteRT 安全绑定；native 句柄由 Kotlin 显式释放。

## 架构

```text
Compose → ViewModel → LiteRtNative（JNI）→ rustlib → litert-android → LiteRT
```

## 环境要求

- `minSdk 29`，`targetSdk/compileSdk 37`
- ABI：`arm64-v8a`、`x86_64`
- NDK：`30.0.16248370`
- Rust `1.100.1+`，并安装 `cargo-ndk`
- LiteRT `2.5.0`

```bash
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-ndk
export ANDROID_NDK_HOME=/path/to/android-ndk
```

## 运行前准备

### 1. 放置 LiteRT 动态库

将 LiteRT SDK 的 `.so` 放到：

```text
rustlib/litert-android/prebuilt/
├── android_arm64/
│   ├── libLiteRt.so
│   ├── libLiteRtClGlAccelerator.so      # 可选
│   └── libLiteRtWebGpuAccelerator.so   # 可选
└── android_x86_64/
    └── ...
```

> `LITERT_LIB_DIR` 只影响 Rust 链接搜索；Gradle 打包当前固定从上述 `prebuilt/<abi>/` 目录复制 `.so`。

### 2. 放置 SAM 模型（仅 SAM 页面需要）

以下大模型未入库，需自行放到 `app/src/main/assets/sam/`：

```text
sam2_tiny_image_encoder_v2_fp16.tflite
sam2_tiny_mask_decoder_v2_fp16.tflite
```

模型尺寸、校验值和 LiteRT 库下载方式见 [`rustlib/litert-android/README.md`](rustlib/litert-android/README.md)。

## 构建运行

```bash
./gradlew :app:assembleDebug
./gradlew :app:installDebug
```

Gradle 会自动调用 `cargo ndk` 构建 `librustlib.so`，并打包 LiteRT 运行时。

手动构建 Rust：

```bash
cd rustlib
cargo ndk -t arm64-v8a -P 29 -o ./jniLibs build --release
```

## 测试

```bash
# Android 仪器化测试
./gradlew :app:connectedDebugAndroidTest

# Rust 纯逻辑测试（需显式指定本机 target）
cd rustlib
cargo test --lib --target x86_64-apple-darwin
```

Apple Silicon 主机将 target 换为 `aarch64-apple-darwin`。

## 开发约定

- UI 使用 MVI 和单向数据流，Composable 不承载业务逻辑。
- 用户可见文案统一放入 `strings.xml`。
- Kotlin 日志使用 Timber，Rust 日志使用 `log`，日志内容使用英文。
- Rust 代码统一位于 `rustlib/`，JNI 只传递路径、基本类型和必要数组。

完整约束见 [`AGENTS.md`](AGENTS.md)，绑定层 API 见 [`rustlib/litert-android/README.md`](rustlib/litert-android/README.md)。
