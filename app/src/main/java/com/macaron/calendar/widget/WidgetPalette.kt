package com.macaron.calendar.widget

import android.content.Context
import android.os.Build
import androidx.annotation.RequiresApi

/**
 * Colours of one widget render.
 *
 * On Android 12 and newer every colour is read from the system Material You
 * palette, which is derived from the wallpaper: a green wallpaper gives a green
 * widget instead of the pink one that clashed with it. Older releases (and a
 * device that cannot resolve the palette) keep the fixed macaron tokens copied
 * from `ui/theme/Theme.kt`. A [android.widget.RemoteViews] layout is inflated by
 * the launcher, so it cannot read the Compose theme; keep this the only copy
 * used by the widgets.
 *
 * The background tints are null in the fixed palette: the card, pill and dot
 * drawables then keep the colours they were authored with.
 */
internal class WidgetPalette private constructor(
    val textPrimary: Int,
    val textSecondary: Int,
    val accent: Int,
    val onAccent: Int,
    val weekend: Int,
    val term: Int,
    val cnFestival: Int,
    val foreignFestival: Int,
    val restText: Int,
    val workText: Int,
    val arrowText: Int,
    val card: Int?,
    val restBackground: Int?,
    val workBackground: Int?,
    val arrowBackground: Int?,
    val todayBackground: Int?,
    val dot: Int?,
) {

    /** True when the colours follow the wallpaper. */
    val dynamic: Boolean get() = card != null

    companion object {

        private val FIXED = WidgetPalette(
            // `textPrimary` #201D24
            textPrimary = 0xFF201D24.toInt(),
            // `textSecondary` #5B5059 — dark enough to survive a translucent widget over a busy wallpaper
            textSecondary = 0xFF5B5059.toInt(),
            // `accent` #E86A93
            accent = 0xFFE86A93.toInt(),
            onAccent = 0xFFFFFFFF.toInt(),
            // `weekend` #E8707E
            weekend = 0xFFE8707E.toInt(),
            // 节气 #2F8F7B
            term = 0xFF2F8F7B.toInt(),
            // 中国节日 #C2452F
            cnFestival = 0xFFC2452F.toInt(),
            // 外国节日 #3F7FC0
            foreignFestival = 0xFF3F7FC0.toInt(),
            // `mintText` #2E8B6F — the "休" badge label.
            restText = 0xFF2E8B6F.toInt(),
            // `peachText` #B85C2E — the "班" badge label.
            workText = 0xFFB85C2E.toInt(),
            // the month arrows, #6B58C4
            arrowText = 0xFF6B58C4.toInt(),
            card = null,
            restBackground = null,
            workBackground = null,
            arrowBackground = null,
            todayBackground = null,
            dot = null,
        )

        fun of(context: Context): WidgetPalette {
            if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return FIXED
            return runCatching { fromWallpaper(context) }.getOrDefault(FIXED)
        }

        /**
         * Material You tones for a light card: the primary container carries the
         * card, its darkest tones the text, tone 40 marks today, and the
         * secondary / tertiary palettes keep solar terms and 班 badges apart
         * from the accent. Chinese and foreign festivals stay red and blue.
         */
        @RequiresApi(Build.VERSION_CODES.S)
        private fun fromWallpaper(context: Context): WidgetPalette {
            val res = context.resources
            fun tone(id: Int): Int = res.getColor(id, context.theme)
            return WidgetPalette(
                textPrimary = tone(android.R.color.system_accent1_900),
                textSecondary = tone(android.R.color.system_accent1_700),
                accent = tone(android.R.color.system_accent1_600),
                onAccent = tone(android.R.color.system_accent1_0),
                weekend = tone(android.R.color.system_accent1_700),
                term = tone(android.R.color.system_accent2_700),
                cnFestival = FIXED.cnFestival,
                foreignFestival = FIXED.foreignFestival,
                restText = tone(android.R.color.system_accent1_900),
                workText = tone(android.R.color.system_accent3_900),
                arrowText = tone(android.R.color.system_accent1_800),
                card = tone(android.R.color.system_accent1_100),
                restBackground = tone(android.R.color.system_accent1_200),
                workBackground = tone(android.R.color.system_accent3_200),
                arrowBackground = tone(android.R.color.system_accent1_200),
                todayBackground = tone(android.R.color.system_accent1_600),
                dot = tone(android.R.color.system_accent1_600),
            )
        }
    }
}
