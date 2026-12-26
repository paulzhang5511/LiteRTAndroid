package com.litert.app.verify.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Card
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.litert.app.R
import com.litert.app.ui.theme.LiteRTAndroidTheme

/**
 * 会话信息卡片：编译耗时 / 签名数量 / 输入输出张量名。
 *
 * 展示 LiteRT 自省（introspection）能力的结果，
 * 佐证 native 会话确实持有真实的编译产物。
 */
@Composable
internal fun SessionInfoCard(
    compileMillis: Long?,
    signatureCount: Int?,
    inputName: String?,
    outputName: String?,
    modifier: Modifier = Modifier,
) {
    Card(modifier = modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            CardTitle(text = stringResource(R.string.session_title))
            HorizontalDivider()
            compileMillis?.let {
                KeyValueRow(
                    label = stringResource(R.string.kv_compile_time),
                    value = stringResource(R.string.stat_ms, it),
                )
            }
            signatureCount?.let {
                KeyValueRow(
                    label = stringResource(R.string.kv_signatures),
                    value = it.toString(),
                )
            }
            inputName?.let {
                KeyValueRow(
                    label = stringResource(R.string.kv_input_tensor),
                    value = it,
                )
            }
            outputName?.let {
                KeyValueRow(
                    label = stringResource(R.string.kv_output_tensor),
                    value = it,
                )
            }
        }
    }
}

/**
 * 预览：完整会话信息。
 */
@Preview(showBackground = true)
@Composable
private fun SessionInfoCardPreview() {
    LiteRTAndroidTheme {
        SessionInfoCard(
            compileMillis = 320L,
            signatureCount = 1,
            inputName = "input_1",
            outputName = "MobilenetV2/Predictions/Softmax",
        )
    }
}
