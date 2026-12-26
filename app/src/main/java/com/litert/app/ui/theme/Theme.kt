package com.litert.app.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

/**
 * 深空科技配色方案。
 *
 * 深空黑背景 + 霓虹渐变强调色，关闭动态取色以稳定品牌识别。
 */
private val TechDarkColorScheme = darkColorScheme(
    primary = BrandIndigo,
    onPrimary = TextPrimary,
    primaryContainer = BrandIndigoContainer,
    onPrimaryContainer = OnBrandIndigoContainer,
    secondary = BrandBlue,
    onSecondary = Ink,
    secondaryContainer = BrandIndigoContainer,
    onSecondaryContainer = OnBrandIndigoContainer,
    tertiary = BrandEmerald,
    onTertiary = Ink,
    tertiaryContainer = BrandEmeraldContainer,
    onTertiaryContainer = OnBrandEmeraldContainer,
    background = Ink,
    onBackground = TextPrimary,
    surface = Ink,
    onSurface = TextPrimary,
    surfaceVariant = SlateSurfaceHigh,
    onSurfaceVariant = TextSecondary,
    outline = Color(0xFF334155),
    outlineVariant = SlateBorder,
    error = Color(0xFFF87171),
    onError = Ink,
    errorContainer = Color(0xFF3B0D16),
    onErrorContainer = Color(0xFFFECACA),
)

/**
 * 应用统一主题入口。
 */
@Composable
fun LiteRTAndroidTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = TechDarkColorScheme,
        typography = Typography,
        content = content,
    )
}
