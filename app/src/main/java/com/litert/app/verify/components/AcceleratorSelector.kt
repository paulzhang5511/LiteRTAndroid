package com.litert.app.verify.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.litert.app.R
import com.litert.app.verify.Accelerator
import com.litert.app.ui.theme.LiteRTAndroidTheme

/**
 * 加速器单选段按钮（M3 SegmentedButton）。
 *
 * 替代原先的 FilterChip 行：单选语义下段按钮提供更明确的选中态
 * 与更紧凑的布局，是 M3 推荐的单选控件。
 */
@Composable
internal fun AcceleratorSelector(
    selected: Accelerator,
    enabled: Boolean,
    onSelect: (Accelerator) -> Unit,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier = modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        CardTitle(text = stringResource(R.string.kv_accelerator))
        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            Accelerator.entries.forEachIndexed { index, accelerator ->
                SegmentedButton(
                    selected = selected == accelerator,
                    onClick = { onSelect(accelerator) },
                    shape = SegmentedButtonDefaults.itemShape(
                        index = index,
                        count = Accelerator.entries.size,
                    ),
                    enabled = enabled,
                    label = { Text(acceleratorLabel(accelerator)) },
                )
            }
        }
    }
}

/** 把加速器枚举映射为本地化文案（文案一律来自 strings.xml）。 */
@Composable
internal fun acceleratorLabel(accelerator: Accelerator): String = when (accelerator) {
    Accelerator.CPU -> stringResource(R.string.accelerator_cpu)
    Accelerator.GPU -> stringResource(R.string.accelerator_gpu)
    Accelerator.NPU -> stringResource(R.string.accelerator_npu)
}

/**
 * 预览：默认选中 CPU。
 */
@Preview(showBackground = true)
@Composable
private fun AcceleratorSelectorPreview() {
    LiteRTAndroidTheme {
        AcceleratorSelector(
            selected = Accelerator.CPU,
            enabled = true,
            onSelect = {},
        )
    }
}

/**
 * 预览：执行中（禁用态）。
 */
@Preview(showBackground = true)
@Composable
private fun AcceleratorSelectorDisabledPreview() {
    LiteRTAndroidTheme {
        AcceleratorSelector(
            selected = Accelerator.GPU,
            enabled = false,
            onSelect = {},
        )
    }
}
