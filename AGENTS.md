# AGENTS.md

> 面向 AI 编码代理（OpenCode、Claude Code等）。
> 在本仓库中编写、修改、审查代码前，**必须先完整阅读并严格遵守本文件**。
> 规则冲突时，按以下优先级：**本文件强制约束 > 技能指令 > 项目 SPEC > 代码既有实现**。

---

**职责边界**：`rustlib/` 是 LiteRT Android 安全绑定（`litert-android` 子 crate）与推理 JNI 桥；`app/` 是壳与验证 UI。**UI 需求默认不改动 `rustlib`**；LiteRT 绑定层能力变更必须先对齐 SPEC 并完成评审。本仓库定位为 **LiteRT 端侧推理验证工程**，不包含渲染引擎。

---

## 2. 全局强制约束（最高优先级）

以下规则**不可协商、不可绕过**，任何 PR/改动如违反，视为错误实现。

### 2.1 代码风格与注释

1. **简体中文注释要求**
    - 所有 Kotlin/Rust 的公开类型、公开函数、trait/接口、复杂私有逻辑，必须附带**简体中文注释**。

2. **英文日志要求**
    - Android（Kotlin）侧统一使用 **Timber**：`Timber.d/i/w/e`
    - Rust 侧统一使用 **`log` crate**，经 `android_logger` 桥接到 Logcat
    - 所有运行时日志文案必须使用**英文**，禁止中文日志、禁止拼接到 tag。

### 2.2 架构约束

3. **严格遵循官方 Jetpack Compose 推荐架构**
    - 强制单向数据流（UDF）：状态向下流动，事件向上流动。
    - 状态上提：Composable 不持有业务状态来源。
    - Composable 必须做到**无业务逻辑**，仅负责渲染与事件转发。
    - 依赖方向严格单向：**UI → Domain → Data**；禁止 Data/Domain 反向依赖 UI。
    - 每个页面/屏幕必须采用 MVI Contract 四件套：
        - `UiState`
        - `UiIntent` / `UiEvent`
        - `UiEffect`
        - `ViewModel`；
    - Compose组件必须可预览 @Preview

### 2.4 国际化（i18n）

7. **禁止硬编码用户可见文案**
    - 所有用户可见字符串必须放在 `strings.xml` 中，并使用 `@StringRes`。
    - 默认语言：英语，位于 `values/strings.xml`
    - 简体中文：位于 `values-zh-rCN/strings.xml`
    - 不得在代码中拼接 UI 文案，不得直接写中文或英文到 Composable/Toast/Snackbar/异常提示里。

### 2.5 JNI / Rust 边界约束

8. **跨 JNI 只允许传文件路径 / 基本类型 / 数组**
    - 会话句柄以 `jlong` 传递，Kotlin 侧持有并显式 `close`，Rust 侧保证只释放一次。
    - 已落盘文件（模型 / 验证输入）一律通过**路径字符串**传递；float 数组跨 JNI 编组仅用于小规模验证输入输出。
    - 大规模像素管线如需引入（如 `DirectByteBuffer` 零拷贝直传），必须在注释中明确生命周期与所有权，并经 SPEC 认可。

9. **Rust 代码位置约束**
    - 所有 Rust 代码必须位于仓库根目录下的 `rustlib/` 目录。
    - 禁止在其他目录散落 `.rs` 文件、Cargo 工程或原生代码。
    - 平台无关的算法/数学逻辑与 Android 专属代码必须用 `cfg(target_os = "android")` 分离，保证桌面端可 `cargo test`。

10. **Rust 交叉编译与 `.so` 打包约束**
    - Android 目标交叉编译使用 **cargo-ndk**，链接器已配置在 `~/.cargo/config.toml`（`[target.<triple>].linker` 指向 NDK 工具链 clang）。
    - 产出 `.so` 的命令（在 `rustlib/` 下执行）：
        ```bash
        cargo ndk -t arm64-v8a -o ./jniLibs build --release
        ```
    - `.so` 为构建产物，**不提交到 git**（已由 `.gitignore` 的 `*.so` 规则排除）。
    - Rust 侧 JNI 调用使用 `jni = "0.22"` crate，**禁止引入 `ndk`/`ndk-sys` 封装**。

11. **ndk版本: 30.0.16248370**

### 2.8 可维护性约束

12. **组件化与模块化**
    - Kotlin 与 Rust 都必须按职责清晰模块化/组件化：
        - 高内聚、低耦合
        - 单一职责
        - 明确公开 API，隐藏实现细节
    - 禁止“上帝类”“上帝文件”“utils 大杂烩”。
    - 新功能优先新建清晰模块，而不是往现有文件里继续堆叠。

---

### 2.9 提交代码，禁止使用 code-commit 技能


---

## 4. 技能驱动执行模型（Skill-Driven Execution）

本仓库采用**技能优先**的工作方式。禁止跳过技能直接“快速改一下”。

### 4.1 核心规则

1. **只要任务匹配某技能，必须调用该技能。**
2. **只要技能适用，绝不能直接徒手实现。**
3. **必须完整遵循技能指令，不得选择性应用。**
4. 在开始动手前，先判断任务属于哪个生命周期阶段，并选择对应技能。

### 4.2 任务类型 → 技能映射

| 任务类型 | 应使用技能 | 说明 |
|---|---|---|
| 新功能 / 新特性 | `spec-driven-development` → `incremental-implementation` → `test-driven-development` | 先对齐 SPEC，再分小步实现并测试 |
| 规划 / 任务拆解 | `planning-and-task-breakdown` | 输出计划时新建 `tasks/plan.md`、`tasks/todo.md`（已完成里程碑统一在 `tasks/archive/`） |
| Bug / 崩溃 / 异常行为 | `debugging-and-error-recovery` | 先复现、再定位、再修复、再回归 |
| 代码审查 / 质量检查 | `code-review-and-quality` | 检查架构、命名、边界、测试、性能 |
| 重构 / 简化代码 | `code-simplification` | 保持行为不变，降低复杂度 |
| API / 接口 / JNI 设计 | `api-and-interface-design` | 明确所有权、边界、错误模型 |
| UI / Compose 页面与组件 | `frontend-ui-engineering` | 遵循 UDF、MVI、预览要求、无硬编码文案 |

### 4.3 生命周期 → 技能映射

| 阶段 | 目标 | 技能 |
|---|---|---|
| DEFINE（定义） | 对齐需求与边界 | `spec-driven-development`，以 `SPEC.md` 能力地图索引的模块规格为准 |
| PLAN（规划） | 拆任务、排顺序、识风险 | `planning-and-task-breakdown`，以 `tasks/plan.md` / `tasks/todo.md` 为准（历史里程碑见 `tasks/archive/`） |
| BUILD（构建） | 小步增量实现 | `incremental-implementation` + `test-driven-development` |
| VERIFY（验证） | 修复问题并验证 | `debugging-and-error-recovery` |
| REVIEW（审查） | 质量把关 | `code-review-and-quality` |
| SHIP（发布） | 交付与发布检查 | `shipping-and-launch` |

### 4.4 禁止的反模式（Anti-Rationalization）

以下想法一律视为错误，**必须忽略**：

- “这个改动很小，不需要走技能。”
- “我先直接实现，回头再补测试/文档。”
- “我先随便写一版，能跑就行。”
- “我先收集点上下文再决定用不用技能。”
- “现有代码已经这样写了，所以我可以继续这么写。”
  （若既有代码违反本文件，应在合适范围内修正，而不是复制坏模式。）

**正确行为**：遇到任务，先判定阶段 → 选择对应技能 → 严格按技能和本文件执行。

---

## 5. 代码修改通用要求

在进行任何改动时，默认遵循以下要求：

1. **先对齐需求，再动代码**：涉及 `rustlib/`（LiteRT 绑定 / JNI 桥）能力变更时，先写明边界与错误模型并完成评审，再实施；纯 `app/` UI 改动按需对齐即可。
2. **小步提交**：每次改动聚焦单一目标，避免混杂无关重构。
3. **测试随行**：
    - Rust 核心逻辑（算法、几何、编码、管线参数）必须补单测；
    - Kotlin 关键逻辑、ViewModel、Reducer、状态转换必须补单测；
    - JNI 边界修改必须做真机/模拟器验证。
4. **不破坏预览**：修改 Compose 后确保 `@Preview` 仍可编译运行。
5. **不引入硬编码**：新增 UI 文案一律进 `strings.xml`。
6. **不破坏依赖方向**：UI 层不得绕过 Domain 直接访问 Data/底层实现。
7. **不绕过 Rust 目录约束**：所有 Rust 改动只发生在 `rustlib/`；UI 需求默认不触碰 `rustlib`。
8. **日志与注释语言分离**：注释中文，日志英文。

---
