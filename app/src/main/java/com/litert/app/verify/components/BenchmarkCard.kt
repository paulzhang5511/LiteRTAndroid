package com.litert.app.verify.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Card
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.litert.app.R
import com.litert.app.ui.theme.LiteRTAndroidTheme
import com.litert.app.verify.BenchmarkResult

/**
 * 基准测试卡片：P50 大数 + P95 / 平均 / 最快 / 最慢 统计网格。
 *
 * P50 作为视觉焦点（headline 级大数），P95 暴露长尾抖动，
 * 其余指标以两列网格呈现，一眼读完整组数据。
 */
@Composable
internal fun BenchmarkCard(
    benchmark: BenchmarkResult?,
    enabled: Boolean,
    onRunBenchmark: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Card(modifier = modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            CardTitle(text = stringResource(R.string.section_benchmark))
            OutlinedButton(
                onClick = onRunBenchmark,
                enabled = enabled,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(stringResource(R.string.benchmark_run))
            }
            benchmark?.let { result ->
                HorizontalDivider()
                Text(
                    text = stringResource(
                        R.string.benchmark_runs,
                        result.runs,
                        result.warmupRuns,
                    ),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                // P50 主指标：稳态中位水平。
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(
                        text = stringResource(R.string.stat_ms, result.p50Millis),
                        style = MaterialTheme.typography.headlineMedium,
                    )
                    CardTitle(
                        text = stringResource(R.string.stat_p50),
                        style = MaterialTheme.typography.labelMedium,
                    )
                }
                // 其余指标：两列统计网格。
                Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                    StatCell(
                        label = stringResource(R.string.stat_p95),
                        value = stringResource(R.string.stat_ms, result.p95Millis),
                        modifier = Modifier.weight(1f),
                    )
                    StatCell(
                        label = stringResource(R.string.stat_mean),
                        value = stringResource(R.string.stat_ms, result.meanMillis),
                        modifier = Modifier.weight(1f),
                    )
                }
                Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                    StatCell(
                        label = stringResource(R.string.stat_best),
                        value = stringResource(R.string.stat_ms, result.bestMillis),
                        modifier = Modifier.weight(1f),
                    )
                    StatCell(
                        label = stringResource(R.string.stat_worst),
                        value = stringResource(R.string.stat_ms, result.worstMillis),
                        modifier = Modifier.weight(1f),
                    )
                }
            }
        }
    }
}

/** 单个统计单元：标签在上、数值在下。 */
@Composable
private fun StatCell(
    label: String,
    value: String,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier = modifier,
        verticalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        CardTitle(
            text = label,
            style = MaterialTheme.typography.labelMedium,
        )
        Text(
            text = value,
            style = MaterialTheme.typography.titleMedium,
        )
    }
}

/**
 * 预览：基准测试完成。
 */
@Preview(showBackground = true)
@Composable
private fun BenchmarkCardPreview() {
    LiteRTAndroidTheme {
        BenchmarkCard(
            benchmark = BenchmarkResult(
                warmupRuns = 5,
                runs = 50,
                p50Millis = 42,
                p95Millis = 55,
                meanMillis = 43,
                bestMillis = 40,
                worstMillis = 61,
            ),
            enabled = true,
            onRunBenchmark = {},
        )
    }
}
