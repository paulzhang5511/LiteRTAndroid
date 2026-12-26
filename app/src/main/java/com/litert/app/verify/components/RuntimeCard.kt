package com.litert.app.verify.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.litert.app.R
import com.litert.app.ui.theme.LiteRTAndroidTheme
import com.litert.app.verify.Accelerator

/**
 * 运行环境卡片：品牌标语 + 运行时 / 模型 / 加速器键值信息。
 *
 * 作为页面首个信息区块，回答"我在用什么环境验证什么模型"。
 */
@Composable
internal fun RuntimeCard(
    runtimeVersion: String?,
    accelerator: Accelerator,
    modifier: Modifier = Modifier,
) {
    ElevatedCard(modifier = modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(
                text = stringResource(R.string.brand_tagline),
                style = MaterialTheme.typography.titleLarge,
            )
            HorizontalDivider()
            KeyValueRow(
                label = stringResource(R.string.kv_runtime),
                value = runtimeVersion ?: stringResource(R.string.value_unknown),
            )
            KeyValueRow(
                label = stringResource(R.string.kv_model),
                value = stringResource(R.string.model_name),
            )
            KeyValueRow(
                label = stringResource(R.string.kv_accelerator),
                value = acceleratorLabel(accelerator),
            )
        }
    }
}

/**
 * 预览：运行时版本已知。
 */
@Preview(showBackground = true)
@Composable
private fun RuntimeCardPreview() {
    LiteRTAndroidTheme {
        RuntimeCard(
            runtimeVersion = "2.5.0",
            accelerator = Accelerator.GPU,
        )
    }
}

/**
 * 预览：运行时版本未知（native 尚未返回）。
 */
@Preview(showBackground = true)
@Composable
private fun RuntimeCardUnknownPreview() {
    LiteRTAndroidTheme {
        RuntimeCard(
            runtimeVersion = null,
            accelerator = Accelerator.CPU,
        )
    }
}
