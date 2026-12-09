package com.macaron.calendar.widget

/**
 * Colour tokens of `ui/theme/Theme.kt` copied as plain ARGB ints: a
 * [android.widget.RemoteViews] layout is inflated by the launcher, so it cannot
 * read the Compose theme. Keep this the only copy used by the widgets.
 */
internal object WidgetPalette {

    /** `textPrimary` #2E2A28 */
    val TEXT_PRIMARY = 0xFF2E2A28.toInt()

    /** `textSecondary` #6B625A — darkened so it survives a translucent widget over a busy wallpaper */
    val TEXT_SECONDARY = 0xFF6B625A.toInt()

    /** `accent` #E85C86 */
    val ACCENT = 0xFFE85C86.toInt()

    /** `accentDeep` #C93F69 */
    val ACCENT_DEEP = 0xFFC93F69.toInt()

    /** `weekend` #E4698A */
    val WEEKEND = 0xFFE4698A.toInt()

    /** `mintText` #2F7D6A — the "休" badge label. */
    val MINT_TEXT = 0xFF2F7D6A.toInt()

    /** `work` #B45309 — the "班" badge label. */
    val WORK_TEXT = 0xFFB45309.toInt()

    val WHITE = 0xFFFFFFFF.toInt()
}
