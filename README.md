# LiteRTAndroid

LiteRTAndroid 是一个面向 Android 端侧推理的验证工程，使用 **Jetpack Compose + Kotlin + JNI + Rust + LiteRT** 打通模型编译、推理、数值一致性检查、性能基准和交互式分割演示。

当前 App 包含两个页面：

- **Verify**：基于 MobileNet V2 的图像分类验证，支持 CPU / GPU / NPU 编译、CPU 对照和推理基准。
- **SAM**：基于 SAM 2.1 编码器 / 解码器双模型的点提示分割演示。

> 本仓库定位为 LiteRT 端侧推理验证工程，不包含通用渲染引擎。

---

## 1. 架构总览

整体依赖方向保持单向：

```text
Compose UI
    ↓ UiIntent
ViewModel / StateFlow / Channel<UiEffect>
    ↓
LiteRtNative（Kotlin external functions + Closeable 句柄包装）
    ↓ JNI
rustlib（cdylib：LiteRT JNI 桥 + SAM 会话）
    ↓
litert-android（安全 Rust 绑定）
    ↓
libLiteRt.so + GPU / NPU 加速器插件
```

### 模块说明

| 路径 | 职责 |
|---|---|
| `app/` | Android 壳工程、Compose 页面、ViewModel、测试资产和仪器化测试。 |
| `app/src/main/java/com/litert/app/verify/` | LiteRT 验证页及其 MVI Contract、ViewModel、Compose 组件。 |
| `app/src/main/java/com/litert/app/sam/` | SAM 2.1 演示页及其 Contract、ViewModel、图像与掩码组件。 |
| `rustlib/` | Android JNI 动态库 crate，产物为 `librustlib.so`；同时包含可在桌面测试的 SAM 数学层。 |
| `rustlib/src/litert_jni/` | `com.litert.app.LiteRtNative` 对应的 JNI 入口、普通模型会话和 SAM 双模型会话。 |
| `rustlib/src/sam_math.rs` | 平台无关的点编码、归一化、IoU 选择和阈值化逻辑。 |
| `rustlib/litert-android/` | LiteRT C ABI 的安全 Rust 绑定 crate，包含 `build.rs` 和独立使用文档。 |
| `app/src/androidTest/` | JNI、MobileNet 端到端推理、会话生命周期等仪器化测试。 |

注意：Kotlin 源码包名和 JNI 符号使用 `com.litert.app`，而 `applicationId` 为 `com.cutoutstudio.app`，二者按构建配置刻意解耦。

---

## 2. 功能说明

### Verify 验证页

`VerifyViewModel` 在后台线程完成以下工作：

1. 将 assets 中的 MobileNet V2 模型释放到缓存目录。
2. 按 CPU / GPU / NPU 选项编译模型，并持有 native 会话句柄。
3. 解码固定的 `224×224` 输入图，按 NHWC 转为 float 数组并归一化到 `[-1, 1]`。
4. 执行推理、解析 Top-1 结果并统计单次推理耗时。
5. 支持切换加速器或手动重建会话，验证 close / recompile 路径。
6. 使用同一输入分别运行 CPU 参考会话和当前加速器会话，计算：
   - 余弦相似度；
   - 最大绝对偏差。
7. 基准测试先预热 5 次，再连续计时 50 次，输出 P50、P95、均值、最快和最慢耗时。

当前基准耗时包含 Kotlin→JNI 调用以及 `nativeRun` 内每次创建输出缓冲区的开销，不等同于纯 native 推理耗时。

### SAM 演示页

SAM 页面采用“整图编码一次，点击解码多次”的交互：

1. 将演示图缩放为 `1024×1024`。
2. Kotlin 侧把图像写成 RGB888 HWC 原始文件，通过文件路径传给 native，避免大数组直接跨 JNI。
3. Rust 侧完成 ImageNet 归一化、NCHW 排布和编码器推理。
4. 用户点击图像后，将坐标换算到 `1024×1024` 模型空间。
5. `sam_math` 生成 `[1,2,256]` 的 sparse prompt。
6. 解码器输出 3 个候选掩码和 IoU 分数，native 侧按 IoU 选优并阈值化为 `256×256` 的 `0.0/1.0` 掩码。

SAM 会话在 native 侧常驻编码器特征图和解码器缓冲区；未完成整图编码时，解码请求会被拒绝。

### JNI 与会话生命周期

- native 会话句柄以 `jlong` 传递。
- Kotlin 的 `LiteRtNative.Handle` 和 `SamHandle` 实现 `AutoCloseable`，并用 `closed` 标记保证 close 幂等。
- ViewModel 的 `onCleared()` 会释放仍持有的 native 句柄。
- 跨 JNI 的主要数据为文件路径、基本类型、小规模 float 数组和 `256×256` 掩码数组。
- 大图像和大模型文件通过文件路径传递。
- GPU 编译选项在 JNI 层显式设置为 FP32 精度，以降低默认 FP16 对数值敏感模型的影响。

---

## 3. 环境要求

| 组件 | 当前配置 |
|---|---|
| Android `minSdk` | 29 |
| Android `targetSdk` / `compileSdk` | 37（compileSdk minor API level 为 2） |
| ABI | `arm64-v8a`、`x86_64` |
| NDK | `30.0.16248370` |
| Java 源码兼容级别 | 11 |
| Gradle Wrapper | 9.6.0 |
| Gradle daemon JVM | 25（由 `gradle/gradle-daemon-jvm.properties` 声明） |
| Kotlin | `2.4.21` |
| Android Gradle Plugin | `9.5.3` |
| Rust | 绑定 crate 要求 `1.100.1+`，Rust edition 2024 |
| cargo-ndk | 已验证版本为 `4.1.2`，建议使用较新版本 |
| LiteRT | 绑定基于 LiteRT SDK / C ABI 2.5.0 |

需要安装 Rust Android targets：

```bash
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-ndk
```

通过以下任一方式提供 NDK：

```bash
export ANDROID_NDK_HOME=/path/to/android-ndk
export ANDROID_NDK_ROOT=/path/to/android-ndk
```

也可以在根目录 `local.properties` 中配置 `sdk.dir`，Gradle 会查找：

```text
<sdk.dir>/ndk/30.0.16248370
```

---

## 4. 准备 LiteRT 原生运行时

仓库不提交 `*.so`。直接通过 Gradle 构建 APK 前，需要按以下开发布局准备 LiteRT 预编译库：

```text
rustlib/litert-android/prebuilt/
├── android_arm64/
│   ├── libLiteRt.so
│   ├── libLiteRtClGlAccelerator.so
│   └── libLiteRtWebGpuAccelerator.so
└── android_x86_64/
    ├── libLiteRt.so
    ├── libLiteRtClGlAccelerator.so
    └── libLiteRtWebGpuAccelerator.so
```

其中：

- `libLiteRt.so` 是核心运行时，必需。
- `libLiteRtClGlAccelerator.so` 是 OpenGL / OpenCL GPU 加速器插件，可选。
- `libLiteRtWebGpuAccelerator.so` 是 WebGPU 加速器插件，可选；缺失时运行时按设备能力处理。

可从 LiteRT C++ SDK 获取：

<https://developers.google.com/edge/litert/next/cpp_sdk>

### `LITERT_LIB_DIR` 的作用范围

`rustlib/litert-android/build.rs` 的链接搜索逻辑为：

1. 设置了 `LITERT_LIB_DIR` 时，直接使用该目录；
2. 否则使用 `rustlib/litert-android/prebuilt/<android_abi>/`。

注意：`LITERT_LIB_DIR` 应指向**包含当前目标 ABI 的 `libLiteRt.so` 的具体目录**，而不是同时包含 `android_arm64/` 和 `android_x86_64/` 的上层目录。

另外，`app/build.gradle.kts` 的 APK 打包任务当前固定从 `rustlib/litert-android/prebuilt/<abi>/` 复制运行时 `.so`。因此：

- 只手动执行 `cargo ndk build` 时，可以使用 `LITERT_LIB_DIR` 指定链接目录；
- 直接执行 `./gradlew :app:assembleDebug` 时，推荐按上面的仓库内 `prebuilt/` 布局准备文件，或自行调整 Gradle 复制任务。

`DOCS_RS` 环境变量存在时，`litert-android/build.rs` 会跳过原生库链接，仅用于文档构建。

---

## 5. 模型与素材

### 已随工程提供的素材

```text
app/src/main/assets/mobilenet_v2.tflite
app/src/main/assets/grace_hopper_224.jpg
app/src/main/assets/imagenet_labels.txt
app/src/main/assets/sam/prompt_encode_const.bin
app/src/main/assets/sam/sample.png
```

MobileNet V2 输入为 `[1,224,224,3]`，输出维度为 1001。`prompt_encode_const.bin` 包含 768 个小端 float32，用于 SAM 点提示编码。

### 需要自行下载的 SAM 模型

以下模型体积较大，已被 `.gitignore` 排除，需要自行放置：

```text
app/src/main/assets/sam/sam2_tiny_image_encoder_v2_fp16.tflite
app/src/main/assets/sam/sam2_tiny_mask_decoder_v2_fp16.tflite
```

缺少这两个模型时，SAM 会话创建会失败；Verify 页面的 MobileNet 流程不受影响。

模型输入输出形状、文件大小和 SHA-256 校验值见：

```text
rustlib/litert-android/README.md
```

---

## 6. 构建与运行

### 构建 Debug APK

准备好 NDK 和 LiteRT `.so` 后，在仓库根目录执行：

```bash
./gradlew :app:assembleDebug
```

`preBuild` 依赖 `buildRustLib`。Gradle 会依次为 `arm64-v8a` 和 `x86_64` 执行 cargo-ndk release 构建，将 `librustlib.so`、`libLiteRt.so` 和可选 GPU 插件复制到生成的 jniLibs 目录后打包。

仅构建并暂存 Rust 原生库：

```bash
./gradlew :app:buildRustLib
```

安装到已连接设备：

```bash
./gradlew :app:installDebug
```

### 手动构建 Rust 动态库

也可以在 `rustlib/` 目录直接执行：

```bash
cargo ndk -t arm64-v8a -P 29 -o ./jniLibs build --release
cargo ndk -t x86_64 -P 29 -o ./jniLibs build --release
```

产物位于：

```text
rustlib/jniLibs/<abi>/librustlib.so
```

`-P 29` 与 App 的 `minSdk = 29` 对齐。`rustlib/.cargo/config.toml` 还为 Android 目标配置了 16 KB 页面对齐链接参数。

手动集成时，需要同时把 `libLiteRt.so` 和需要的加速器插件放入 App 的 jniLibs。

---

## 7. 测试

### Rust 桌面单元测试

`rustlib/.cargo/config.toml` 将默认构建目标设为 Android，因此在主机上运行测试时必须显式指定 host target。

Apple Silicon macOS：

```bash
cd rustlib
cargo test --lib --target aarch64-apple-darwin
```

Intel macOS：

```bash
cd rustlib
cargo test --lib --target x86_64-apple-darwin
```

这些测试主要覆盖 `sam_math` 中的常量解析、点编码、图像归一化和掩码选择逻辑。`litert-android` crate 本身是 Android-only，不能直接在桌面目标完成链接构建。

性能相关结论应使用 release 测试：

```bash
cargo test --release --lib --target x86_64-apple-darwin -- --nocapture
```

### JVM 单元测试

```bash
./gradlew :app:testDebugUnitTest
```

### Android 仪器化测试

连接真机或模拟器后执行：

```bash
./gradlew :app:connectedDebugAndroidTest
```

仪器化测试覆盖：

- native 库加载和运行时版本读取；
- 文件 / byte array 两种模型编译入口；
- 签名和输入输出名称查询；
- MobileNet V2 端到端分类；
- CPU / GPU 结果对比；
- native 会话关闭及重复 close 的幂等性。

---

## 8. 使用方式

### Verify 页面

1. 启动 App 后进入 **Verify** 标签页。
2. 确认 Runtime 版本已显示。
3. 选择 CPU、GPU 或 NPU。
4. 点击 **Run Inference** 执行一次分类。
5. 使用 **Run Check** 进行当前加速器与 CPU 的数值对照。
6. 使用 **Run Benchmark** 查看 P50、P95 等耗时统计。
7. 使用 **Rebuild Session** 主动关闭并重新编译当前会话。

如果设备不支持所选加速器、模型与委托不兼容，或 native 编译失败，界面会显示统一的本地化错误提示；具体底层原因写入 Logcat。

### SAM 页面

1. 先放置 SAM 2.1 编码器和解码器模型。
2. 进入 **SAM** 标签页。
3. 点击 **Encode Image** 创建双模型会话并编码整图。
4. 编码完成后点击图像中的目标物体。
5. 等待解码器返回掩码，页面会显示掩码覆盖区域、编码耗时和解码耗时。
6. 点击 **Reset Session** 释放 native 会话并清空状态。

---

## 9. 开发约束

修改代码前请阅读根目录 [`AGENTS.md`](./AGENTS.md)。关键约束包括：

- UI 遵循单向数据流和 MVI：状态向下流动，事件向上流动。
- Composable 不持有业务状态来源，不直接访问 native 层。
- 依赖方向保持为 `UI → ViewModel/Domain → Data/Native`。
- 所有用户可见文案放入 `app/src/main/res/values*/strings.xml`，禁止硬编码。
- Kotlin 日志使用 Timber，Rust 日志使用 `log` 并经 `android_logger` 输出。
- 运行时日志使用英文，公开类型、函数和复杂逻辑注释使用简体中文。
- 所有 Rust 代码位于 `rustlib/`；纯平台无关逻辑与 Android JNI 代码通过 `cfg(target_os = "android")` 分离。
- JNI 跨边界只传递文件路径、基本类型和必要数组；句柄使用 `jlong` 并保证只释放一次。
- `*.so`、大型模型、LiteRT 源码快照和构建产物不提交 Git。

`litert-android` 安全绑定的详细 API、模块说明、异步事件和发布注意事项见：

```text
rustlib/litert-android/README.md
```

---

## 10. 常见问题

### Gradle 提示找不到 NDK

设置 `ANDROID_NDK_HOME` / `ANDROID_NDK_ROOT`，或在 `local.properties` 中配置 `sdk.dir`，并通过 SDK Manager 安装 NDK `30.0.16248370`。

### 提示缺少 `libLiteRt.so`

确认对应 ABI 的运行时库已经放到：

```text
rustlib/litert-android/prebuilt/android_arm64/libLiteRt.so
rustlib/litert-android/prebuilt/android_x86_64/libLiteRt.so
```

如果只通过 `LITERT_LIB_DIR` 做手动 cargo 构建，还需要自行处理 APK 打包时的 `.so` 复制。

### SAM 会话创建失败

优先检查：

- 两个 SAM `.tflite` 文件是否已放入 assets；
- 文件是否完整，校验值是否与子 crate README 一致；
- 当前设备是否支持所选 GPU / NPU 加速器；
- Logcat 中 `LiteRtNative` tag 下的 native 错误日志。

可先切换到 CPU 验证模型和预处理链路。

### 桌面 `cargo test` 链接到 Android 目标

这是因为 `rustlib/.cargo/config.toml` 设置了默认 Android target。执行测试时显式传入本机 target，例如：

```bash
cargo test --lib --target x86_64-apple-darwin
```

### GPU 结果与 CPU 有偏差

工程在普通模型会话和 SAM 会话中都将 GPU 精度显式设置为 FP32。若仍存在设备驱动级浮点差异，应结合一致性检查中的余弦相似度和最大绝对偏差判断是否在模型可接受范围内。
