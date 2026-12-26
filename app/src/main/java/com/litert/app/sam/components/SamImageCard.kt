package com.litert.app.sam.components

import android.graphics.Bitmap
import android.graphics.PointF
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.litert.app.R
import com.litert.app.sam.SamContract
import com.litert.app.ui.theme.LiteRTAndroidTheme
import com.litert.app.verify.components.CardTitle

/**
 * SAM 点选交互卡片：演示图 + 掩码叠加 + 点击标记。
 *
 * 点击坐标在本组件内换算到 1024 模型空间后向上转发；掩码与点击标记
 * 按展示尺寸等比缩放绘制，与模型空间保持几何一致。
 */
@Composable
internal fun SamImageCard(
    image: Bitmap?,
    mask: FloatArray?,
    tapPoint: PointF?,
    enabled: Boolean,
    onTap: (x: Float, y: Float) -> Unit,
    modifier: Modifier = Modifier,
) {
    Column(modifier = modifier.fillMaxWidth()) {
        CardTitle(text = stringResource(R.string.sam_image_title))
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .aspectRatio(1f)
                .clip(RoundedCornerShape(16.dp))
                .pointerInput(image, enabled) {
                    if (image != null && enabled) {
                        detectTapGestures { offset ->
                            // 展示坐标 → 1024 模型空间（演示图为正方形，等比换算）。
                            val x = offset.x / size.width * SamContract.MODEL_SPACE
                            val y = offset.y / size.height * SamContract.MODEL_SPACE
                            onTap(x, y)
                        }
                    }
                },
            contentAlignment = Alignment.Center,
        ) {
            if (image == null) {
                Text(
                    text = stringResource(R.string.sam_image_missing),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            } else {
                Image(
                    bitmap = image.asImageBitmap(),
                    contentDescription = stringResource(R.string.sam_image_description),
                    modifier = Modifier.fillMaxSize(),
                    contentScale = ContentScale.Fit,
                )
            }
            MaskOverlay(mask = mask, modifier = Modifier.matchParentSize())
            TapMarker(
                tapPoint = tapPoint,
                imageWidth = image?.width ?: SamContract.MODEL_SPACE,
                modifier = Modifier.matchParentSize(),
            )
        }
        Text(
            text = stringResource(
                if (enabled) R.string.sam_image_hint_ready else R.string.sam_image_hint_busy
            ),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(top = 8.dp),
        )
    }
}

/** 掩码叠加层：把 0/1 掩码按主题色（半透明）渲染成位图后铺满展示区。 */
@Composable
private fun MaskOverlay(
    mask: FloatArray?,
    modifier: Modifier,
) {
    if (mask == null) return
    // 叠加色取自当前主题（半透明 tertiary），颜色决策留在 UI 层。
    val overlayColor = MaterialTheme.colorScheme.tertiary
    val overlayBitmap = remember(mask, overlayColor) {
        buildMaskBitmap(mask, (0x66 shl 24) or (overlayColor.toArgb() and 0xFFFFFF))
    }
    Image(
        bitmap = overlayBitmap.asImageBitmap(),
        contentDescription = null,
        modifier = modifier,
        contentScale = ContentScale.Fit,
    )
}

/** 点击标记层：在点击位置画一个小圆点，直观呈现提示点位置。 */
@Composable
private fun TapMarker(
    tapPoint: PointF?,
    imageWidth: Int,
    modifier: Modifier,
) {
    val markerColor = MaterialTheme.colorScheme.primary
    Canvas(modifier = modifier) {
        val point = tapPoint ?: return@Canvas
        // 点击点在模型空间，按展示宽度换算回绘制坐标。
        val scale = size.width / imageWidth
        drawCircle(
            color = markerColor,
            radius = 12f,
            center = androidx.compose.ui.geometry.Offset(point.x * scale, point.y * scale),
        )
    }
}

/** 把 0/1 掩码转成 256×256 半透明单色位图（纯渲染辅助，无业务逻辑）。 */
private fun buildMaskBitmap(mask: FloatArray, colorArgb: Int): Bitmap {
    val size = SamContract.MODEL_SPACE / 4
    val pixels = IntArray(mask.size)
    for (i in mask.indices) {
        if (mask[i] > 0.5f) {
            pixels[i] = colorArgb
        }
    }
    return Bitmap.createBitmap(pixels, size, size, Bitmap.Config.ARGB_8888)
}

/** 预览：已有图像、无掩码（初始状态）。 */
@Preview(showBackground = true)
@Composable
private fun SamImageCardInitialPreview() {
    LiteRTAndroidTheme {
        SamImageCard(
            image = Bitmap.createBitmap(1024, 1024, Bitmap.Config.ARGB_8888),
            mask = null,
            tapPoint = null,
            enabled = true,
            onTap = { _, _ -> },
        )
    }
}

/** 预览：带掩码与点击点（分割完成状态）。 */
@Preview(showBackground = true)
@Composable
private fun SamImageCardMaskedPreview() {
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
        SamImageCard(
            image = Bitmap.createBitmap(1024, 1024, Bitmap.Config.ARGB_8888),
            mask = mask,
            tapPoint = PointF(512f, 512f),
            enabled = true,
            onTap = { _, _ -> },
        )
    }
}
