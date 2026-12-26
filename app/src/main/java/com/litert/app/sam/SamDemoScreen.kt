package com.litert.app.sam

import android.widget.Toast
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Bolt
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
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.litert.app.R
import com.litert.app.sam.SamContract.UiEffect
import com.litert.app.sam.SamContract.UiIntent
import com.litert.app.sam.SamContract.UiState
import com.litert.app.sam.components.SamImageCard
import com.litert.app.sam.components.SamStatusCard
import com.litert.app.ui.theme.LiteRTAndroidTheme
import com.litert.app.verify.Accelerator
import com.litert.app.verify.components.AcceleratorSelector
import com.litert.app.verify.components.ErrorBanner
import kotlinx.coroutines.flow.collectLatest

/**
 * 「SAM 2.1 演示」页面入口：订阅 ViewModel 状态并转发意图。
 */
@Composable
fun SamDemoScreen(
    viewModel: SamViewModel,
    modifier: Modifier = Modifier,
) {
    val uiState by viewModel.uiState.collectAsState()
    val context = LocalContext.current

    LaunchedEffect(viewModel) {
        viewModel.effect.collectLatest { effect ->
            when (effect) {
                is UiEffect.ShowToast -> {
                    val message = context.getString(effect.messageRes)
                    Toast.makeText(context, message, Toast.LENGTH_SHORT).show()
                }
            }
        }
    }

    SamDemoScreen(
        uiState = uiState,
        onIntent = viewModel::onIntent,
        modifier = modifier,
    )
}

/**
 * 无状态渲染层：只负责渲染 [UiState] 并转发意图。
 *
 * 自上而下按"选择加速器 → 点选分割 → 结果"的信息层级组织：
 * 1. 加速器段按钮 + 主操作「编码整图」；
 * 2. 演示图卡片（点击分割、掩码叠加、提示点标记）；
 * 3. 推理状态卡片（各阶段耗时 + 掩码覆盖率）；
 * 4. 错误横幅与「重置会话」次级操作。
 */
@Composable
fun SamDemoScreen(
    uiState: UiState,
    onIntent: (UiIntent) -> Unit,
    modifier: Modifier = Modifier,
) {
    Scaffold(
        modifier = modifier,
        // 嵌套在主界面 Scaffold 中：系统栏与底部导航由外层统一消费，避免双重内边距。
        contentWindowInsets = WindowInsets(0, 0, 0, 0),
        topBar = { TopAppBar(title = { Text(stringResource(R.string.title_sam)) }) },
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

            AcceleratorSelector(
                selected = uiState.accelerator,
                enabled = !uiState.isRunning,
                onSelect = { onIntent(UiIntent.SelectAccelerator(it)) },
            )

            Button(
                onClick = { onIntent(UiIntent.Encode) },
                enabled = !uiState.isRunning,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Icon(
                    imageVector = Icons.Filled.Bolt,
                    contentDescription = null,
                )
                Text(stringResource(R.string.sam_encode))
            }

            SamImageCard(
                image = uiState.imageBitmap,
                mask = uiState.mask,
                tapPoint = uiState.tapPoint,
                enabled = !uiState.isRunning,
                onTap = { x, y -> onIntent(UiIntent.Tap(x, y)) },
            )

            SamStatusCard(
                createMillis = uiState.createMillis,
                encodeMillis = uiState.encodeMillis,
                decodeMillis = uiState.decodeMillis,
                maskRatio = uiState.maskRatio,
            )

            uiState.error?.let { error ->
                ErrorBanner(messageRes = error.messageRes)
            }

            if (uiState.hasSession) {
                TextButton(
                    onClick = { onIntent(UiIntent.Reset) },
                    enabled = !uiState.isRunning,
                    modifier = Modifier.align(Alignment.CenterHorizontally),
                ) {
                    Icon(
                        imageVector = Icons.Filled.Refresh,
                        contentDescription = null,
                    )
                    Spacer(modifier = Modifier.width(4.dp))
                    Text(stringResource(R.string.sam_reset))
                }
            }

            Spacer(modifier = Modifier.height(8.dp))
        }
    }
}

/**
 * 预览：初始状态。
 */
@Preview(showBackground = true)
@Composable
private fun SamDemoScreenPreview() {
    LiteRTAndroidTheme {
        SamDemoScreen(
            uiState = UiState(),
            onIntent = {},
        )
    }
}

/**
 * 预览：分割完成状态（已编码 + 带掩码与点击点）。
 */
@Preview(showBackground = true)
@Composable
private fun SamDemoScreenResultPreview() {
    val size = 256
    val mask = FloatArray(size * size)
    // 中心圆形掩码，仅用于预览渲染效果。
    for (y in 0 until size) {
        for (x in 0 until size) {
            val dx = x - size / 2
            val dy = y - size / 2
            if (dx * dx + dy * dy < 64 * 64) {
                mask[y * size + x] = 1f
            }
        }
    }
    LiteRTAndroidTheme {
        SamDemoScreen(
            uiState = UiState(
                accelerator = Accelerator.GPU,
                hasSession = true,
                createMillis = 1800L,
                encoded = true,
                encodeMillis = 240L,
                tapPoint = android.graphics.PointF(512f, 512f),
                mask = mask,
                decodeMillis = 12L,
                maskRatio = 0.05f,
            ),
            onIntent = {},
        )
    }
}
