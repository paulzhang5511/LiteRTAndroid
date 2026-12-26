package com.litert.app.sam.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.HorizontalDivider
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.litert.app.R
import com.litert.app.ui.theme.LiteRTAndroidTheme
import com.litert.app.verify.components.CardTitle
import com.litert.app.verify.components.KeyValueRow

/**
 * SAM 推理状态卡片：会话 / 编码 / 解码各阶段耗时与掩码覆盖率。
 *
 * 数值全部由 ViewModel 回写，卡片只负责展示；未执行阶段显示「—」。
 */
@Composable
internal fun SamStatusCard(
    createMillis: Long?,
    encodeMillis: Long?,
    decodeMillis: Long?,
    maskRatio: Float?,
    modifier: Modifier = Modifier,
) {
    ElevatedCard(modifier = modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            CardTitle(text = stringResource(R.string.sam_status_title))
            HorizontalDivider()
            KeyValueRow(
                label = stringResource(R.string.sam_kv_create_time),
                value = formatMillis(createMillis),
            )
            KeyValueRow(
                label = stringResource(R.string.sam_kv_encode_time),
                value = formatMillis(encodeMillis),
            )
            KeyValueRow(
                label = stringResource(R.string.sam_kv_decode_time),
                value = formatMillis(decodeMillis),
            )
            KeyValueRow(
                label = stringResource(R.string.sam_kv_mask_ratio),
                value = maskRatio?.let {
                    stringResource(R.string.sam_mask_ratio_format, it * 100f)
                } ?: "—",
            )
        }
    }
}

/** 把耗时格式化为 "123 ms"，未执行显示 "—"。 */
@Composable
private fun formatMillis(millis: Long?): String =
    millis?.let { stringResource(R.string.sam_millis_format, it) } ?: "—"

/** 预览：全部数值已知。 */
@Preview(showBackground = true)
@Composable
private fun SamStatusCardPreview() {
    LiteRTAndroidTheme {
        SamStatusCard(
            createMillis = 1800L,
            encodeMillis = 240L,
            decodeMillis = 12L,
            maskRatio = 0.32f,
        )
    }
}

/** 预览：初始状态（全部未执行）。 */
@Preview(showBackground = true)
@Composable
private fun SamStatusCardEmptyPreview() {
    LiteRTAndroidTheme {
        SamStatusCard(
            createMillis = null,
            encodeMillis = null,
            decodeMillis = null,
            maskRatio = null,
        )
    }
}
