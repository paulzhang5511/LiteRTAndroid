package com.litert.app.verify.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Card
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.litert.app.R
import com.litert.app.ui.theme.LiteRTAndroidTheme
import com.litert.app.verify.Accelerator

/** 一致性判定阈值：余弦相似度不低于该值视为数值一致。 */
private const val COSINE_PASS_THRESHOLD = 0.999f

/**
 * 一致性对照卡片：同一输入在 CPU 与所选加速器上各推理一次，
 * 以余弦相似度与最大绝对偏差量化委托的数值影响。
 */
@Composable
internal fun ConsistencyCard(
    comparePeer: Accelerator?,
    cosineSimilarity: Float?,
    maxAbsDeviation: Float?,
    enabled: Boolean,
    onRunCheck: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Card(modifier = modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            CardTitle(text = stringResource(R.string.section_consistency))
            OutlinedButton(
                onClick = onRunCheck,
                enabled = enabled,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(stringResource(R.string.consistency_run))
            }
            if (comparePeer != null && cosineSimilarity != null && maxAbsDeviation != null) {
                HorizontalDivider()
                KeyValueRow(
                    label = stringResource(R.string.compare_pair, acceleratorLabel(comparePeer)),
                    value = stringResource(R.string.stat_decimal6, cosineSimilarity),
                )
                KeyValueRow(
                    label = stringResource(R.string.kv_max_deviation),
                    value = stringResource(R.string.stat_decimal6, maxAbsDeviation),
                )
                ConsistencyStatus(pass = cosineSimilarity >= COSINE_PASS_THRESHOLD)
            }
        }
    }
}

/**
 * 一致性结论行：图标 + 文案，不只靠颜色传达状态（满足无障碍要求）。
 */
@Composable
private fun ConsistencyStatus(pass: Boolean) {
    Row(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (pass) {
            Icon(
                imageVector = Icons.Filled.CheckCircle,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.tertiary,
            )
            Text(
                text = stringResource(R.string.consistency_pass),
                style = MaterialTheme.typography.labelLarge,
                color = MaterialTheme.colorScheme.tertiary,
            )
        } else {
            Icon(
                imageVector = Icons.Filled.Warning,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.error,
            )
            Text(
                text = stringResource(R.string.consistency_fail),
                style = MaterialTheme.typography.labelLarge,
                color = MaterialTheme.colorScheme.error,
            )
        }
    }
}

/**
 * 预览：GPU 对照，数值一致。
 */
@Preview(showBackground = true)
@Composable
private fun ConsistencyCardPassPreview() {
    LiteRTAndroidTheme {
        ConsistencyCard(
            comparePeer = Accelerator.GPU,
            cosineSimilarity = 0.99998f,
            maxAbsDeviation = 0.012f,
            enabled = true,
            onRunCheck = {},
        )
    }
}

/**
 * 预览：NPU 对照，超出容差。
 */
@Preview(showBackground = true)
@Composable
private fun ConsistencyCardFailPreview() {
    LiteRTAndroidTheme {
        ConsistencyCard(
            comparePeer = Accelerator.NPU,
            cosineSimilarity = 0.91234f,
            maxAbsDeviation = 0.35f,
            enabled = false,
            onRunCheck = {},
        )
    }
}
