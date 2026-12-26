package com.litert.app.verify

import android.widget.Toast
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.litert.app.R
import com.litert.app.ui.theme.LiteRTAndroidTheme
import com.litert.app.verify.components.AcceleratorSelector
import com.litert.app.verify.components.BenchmarkCard
import com.litert.app.verify.components.ConsistencyCard
import com.litert.app.verify.components.ErrorBanner
import com.litert.app.verify.components.ResultCard
import com.litert.app.verify.components.RuntimeCard
import com.litert.app.verify.components.SessionInfoCard
import kotlinx.coroutines.flow.collectLatest

/**
 * 「LiteRT 验证」页面：展示运行时版本，选择加速器并执行一次端到端推理。
 */
@Composable
fun VerifyScreen(
    viewModel: VerifyViewModel,
    modifier: Modifier = Modifier,
) {
    val uiState by viewModel.uiState.collectAsState()
    val context = LocalContext.current

    LaunchedEffect(viewModel) {
        viewModel.effect.collectLatest { effect ->
            when (effect) {
                is VerifyEffect.ShowToast -> {
                    val message = context.getString(effect.messageRes)
                    Toast.makeText(context, message, Toast.LENGTH_SHORT).show()
                }
            }
        }
    }

    VerifyScreen(
        uiState = uiState,
        onIntent = viewModel::onIntent,
        modifier = modifier,
    )
}

/**
 * 无状态渲染层：只负责渲染 [VerifyUiState] 并转发意图。
 *
 * 布局自上而下按"环境 → 操作 → 结果"的信息层级组织：
 * 1. 运行环境卡片（运行时 / 模型 / 加速器）；
 * 2. 加速器段按钮 + 主操作「运行推理」；
 * 3. 推理结果卡片（成功语义色突出）；
 * 4. 会话信息卡片（编译耗时 / 签名 / 张量名）；
 * 5. 一致性对照与基准测试两张工具卡片；
 * 6. 错误横幅与「重建会话」次级操作。
 */
@Composable
fun VerifyScreen(
    uiState: VerifyUiState,
    onIntent: (VerifyIntent) -> Unit,
    modifier: Modifier = Modifier,
) {
    Scaffold(
        modifier = modifier,
        // 嵌套在主界面 Scaffold 中：系统栏与底部导航由外层统一消费，避免双重内边距。
        contentWindowInsets = WindowInsets(0, 0, 0, 0),
        topBar = { TopAppBar(title = { Text(stringResource(R.string.title_verify)) }) },
    ) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(padding)
                .padding(horizontal = 16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            if (uiState.isRunning) {
                LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
                Text(
                    text = stringResource(R.string.running),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }

            RuntimeCard(
                runtimeVersion = uiState.runtimeVersion,
                accelerator = uiState.accelerator,
            )

            AcceleratorSelector(
                selected = uiState.accelerator,
                enabled = !uiState.isRunning,
                onSelect = { onIntent(VerifyIntent.SelectAccelerator(it)) },
            )

            Button(
                onClick = { onIntent(VerifyIntent.RunInference) },
                enabled = !uiState.isRunning,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(stringResource(R.string.run_inference))
            }

            if (uiState.topLabel != null) {
                ResultCard(
                    topLabel = uiState.topLabel!!,
                    topConfidence = uiState.topConfidence,
                    elapsedMillis = uiState.elapsedMillis,
                )
            }

            if (uiState.hasSession) {
                SessionInfoCard(
                    compileMillis = uiState.compileMillis,
                    signatureCount = uiState.signatureCount,
                    inputName = uiState.inputName,
                    outputName = uiState.outputName,
                )
            }

            ConsistencyCard(
                comparePeer = uiState.comparePeer,
                cosineSimilarity = uiState.cosineSimilarity,
                maxAbsDeviation = uiState.maxAbsDeviation,
                enabled = !uiState.isRunning,
                onRunCheck = { onIntent(VerifyIntent.RunConsistencyCheck) },
            )

            BenchmarkCard(
                benchmark = uiState.benchmark,
                enabled = !uiState.isRunning,
                onRunBenchmark = { onIntent(VerifyIntent.RunBenchmark) },
            )

            uiState.error?.let { error ->
                ErrorBanner(messageRes = error.messageRes)
            }

            if (uiState.hasSession) {
                TextButton(
                    onClick = { onIntent(VerifyIntent.ResetSession) },
                    enabled = !uiState.isRunning,
                    modifier = Modifier.align(Alignment.CenterHorizontally),
                ) {
                    Icon(
                        imageVector = Icons.Filled.Refresh,
                        contentDescription = null,
                    )
                    Spacer(modifier = Modifier.width(4.dp))
                    Text(stringResource(R.string.rebuild_session))
                }
            }

            Spacer(modifier = Modifier.height(8.dp))
        }
    }
}

/**
 * 预览：默认状态。
 */
@Preview(showBackground = true)
@Composable
private fun VerifyScreenPreview() {
    LiteRTAndroidTheme {
        VerifyScreen(
            uiState = VerifyUiState(runtimeVersion = "2.5.0"),
            onIntent = {},
        )
    }
}

/**
 * 预览：推理完成状态（含会话自省信息与基准结果）。
 */
@Preview(showBackground = true)
@Composable
private fun VerifyScreenResultPreview() {
    LiteRTAndroidTheme {
        VerifyScreen(
            uiState = VerifyUiState(
                runtimeVersion = "2.5.0",
                hasSession = true,
                compileMillis = 320L,
                signatureCount = 1,
                inputName = "input_1",
                outputName = "MobilenetV2/Predictions/Softmax",
                topLabel = "military uniform",
                topConfidence = 0.71f,
                elapsedMillis = 85L,
                comparePeer = Accelerator.GPU,
                cosineSimilarity = 0.99998f,
                maxAbsDeviation = 0.012f,
                benchmark = BenchmarkResult(
                    warmupRuns = 5,
                    runs = 50,
                    p50Millis = 42,
                    p95Millis = 55,
                    meanMillis = 43,
                    bestMillis = 40,
                    worstMillis = 61,
                ),
            ),
            onIntent = {},
        )
    }
}

/**
 * 预览：执行中状态（主按钮与工具入口禁用，顶部出现进度条）。
 */
@Preview(showBackground = true)
@Composable
private fun VerifyScreenRunningPreview() {
    LiteRTAndroidTheme {
        VerifyScreen(
            uiState = VerifyUiState(
                runtimeVersion = "2.5.0",
                hasSession = true,
                isRunning = true,
                error = VerifyError.ACCELERATOR_UNAVAILABLE,
            ),
            onIntent = {},
        )
    }
}
