package com.xstudio.app.ui.theme

import android.os.Build
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp

val StudioBlack = Color(0xFF09090B)
val StudioSurface = Color(0xFF111113)
val StudioCard = Color(0xFF18181B)
val StudioBorder = Color(0xFF27272A)
val StudioMuted = Color(0xFF71717A)
val StudioSubtext = Color(0xFFA1A1AA)
val StudioText = Color(0xFFFAFAFA)
val StudioSuccess = Color(0xFF34D399)
val StudioWarning = Color(0xFFFBBF24)
val StudioError = Color(0xFFFB7185)

private val XStudioDarkColors = darkColorScheme(
    primary = Color.White,
    onPrimary = StudioBlack,
    primaryContainer = StudioCard,
    onPrimaryContainer = StudioText,
    secondary = Color(0xFFD4D4D8),
    onSecondary = StudioBlack,
    secondaryContainer = StudioCard,
    onSecondaryContainer = StudioText,
    background = StudioBlack,
    onBackground = StudioText,
    surface = StudioSurface,
    onSurface = StudioText,
    surfaceVariant = StudioCard,
    onSurfaceVariant = StudioSubtext,
    surfaceContainerLowest = StudioBlack,
    surfaceContainerLow = StudioSurface,
    surfaceContainer = Color(0xFF141417),
    surfaceContainerHigh = StudioCard,
    surfaceContainerHighest = Color(0xFF222226),
    outline = StudioBorder,
    outlineVariant = Color(0xFF1F1F23),
    error = StudioError,
    onError = StudioBlack,
)

private val XStudioTypography = Typography(
    titleLarge = TextStyle(fontWeight = FontWeight.SemiBold, fontSize = 20.sp, letterSpacing = (-0.3).sp),
    titleMedium = TextStyle(fontWeight = FontWeight.SemiBold, fontSize = 15.sp),
    titleSmall = TextStyle(fontWeight = FontWeight.SemiBold, fontSize = 13.sp),
    bodyMedium = TextStyle(fontWeight = FontWeight.Normal, fontSize = 13.sp, lineHeight = 18.sp),
    bodySmall = TextStyle(fontWeight = FontWeight.Normal, fontSize = 11.sp, lineHeight = 16.sp),
    labelMedium = TextStyle(fontWeight = FontWeight.Medium, fontSize = 11.sp, fontFamily = FontFamily.SansSerif),
    labelSmall = TextStyle(fontWeight = FontWeight.Medium, fontSize = 10.sp, fontFamily = FontFamily.Monospace),
)

@Composable
fun XStudioTheme(
    useDynamicColor: Boolean = false,
    content: @Composable () -> Unit,
) {
    val context = LocalContext.current
    val colors = if (useDynamicColor && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        dynamicDarkColorScheme(context)
    } else {
        XStudioDarkColors
    }

    MaterialTheme(
        colorScheme = colors,
        typography = XStudioTypography,
        content = content,
    )
}
