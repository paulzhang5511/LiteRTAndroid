package com.litert.app.verify.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.litert.app.R
import com.litert.app.ui.theme.LiteRTAndroidTheme

/**
 * 推理结果卡片：Top-1 标签 + 置信度进度条 + 耗时。
 *
 * 使用成功语义色（tertiary 容器），与普通信息卡片拉开层级，
 * 让"推理成功"在视觉上第一时间被捕捉。
 */
@Composable
internal fun ResultCard(
    topLabel: String,
    topConfidence: Float?,
    elapsedMillis: Long?,
    modifier: Modifier = Modifier,
) {
    Card(
        modifier = modifier.fillMaxWidth(),
        colors = CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.tertiaryContainer,
            contentColor = MaterialTheme.colorScheme.onTertiaryContainer,
        ),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(
                    imageVector = Icons.Filled.CheckCircle,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.tertiary,
                )
                CardTitle(
                    text = stringResource(R.string.inference_result_title),
                    style = MaterialTheme.typography.labelMedium,
                )
            }
            Text(
                text = topLabel,
                style = MaterialTheme.typography.headlineMedium,
            )
            if (topConfidence != null) {
                LinearProgressIndicator(
                    progress = { topConfidence },
                    modifier = Modifier.fillMaxWidth(),
                    color = MaterialTheme.colorScheme.tertiary,
                    trackColor = MaterialTheme.colorScheme.onTertiaryContainer.copy(alpha = 0.15f),
                )
                Text(
                    text = stringResource(R.string.stat_percent, topConfidence * 100f),
                    style = MaterialTheme.typography.labelLarge,
                )
            }
            if (elapsedMillis != null) {
                Text(
                    text = stringResource(R.string.result_time, elapsedMillis.toFloat()),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onTertiaryContainer.copy(alpha = 0.7f),
                )
            }
        }
    }
}

/**
 * 预览：完整结果。
 */
@Preview(showBackground = true)
@Composable
private fun ResultCardPreview() {
    LiteRTAndroidTheme {
        ResultCard(
            topLabel = "military uniform",
            topConfidence = 0.798f,
            elapsedMillis = 5L,
        )
    }
}
