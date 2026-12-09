package com.macaron.calendar.widget

/**
 * Colour tokens of `ui/theme/Theme.kt` copied as plain ARGB ints: a
 * [android.widget.RemoteViews] layout is inflated by the launcher, so it cannot
 * read the Compose theme. Keep this the only copy used by the widgets.
 */
internal object WidgetPalette {

    /** `textPrimary` #201D24 */
    val TEXT_PRIMARY = 0xFF201D24.toInt()

    /** `textSecondary` #5B5059 — dark enough to survive a translucent widget over a busy wallpaper */
    val TEXT_SECONDARY = 0xFF5B5059.toInt()

    /** `accent` #E86A93 */
    val ACCENT = 0xFFE86A93.toInt()

    /** `accentDeep` #C2456F */
    val ACCENT_DEEP = 0xFFC2456F.toInt()

    /** 节气 #2F8F7B */
    val TERM_TEXT = 0xFF2F8F7B.toInt()

    /** 中国节日 #C2452F */
    val CN_FESTIVAL = 0xFFC2452F.toInt()

    /** 外国节日 #3F7FC0 */
    val FOREIGN_FESTIVAL = 0xFF3F7FC0.toInt()

    /** `weekend` #E8707E */
    val WEEKEND = 0xFFE8707E.toInt()

    /** `mintText` #2E8B6F — the "休" badge label. */
    val MINT_TEXT = 0xFF2E8B6F.toInt()

    /** `peachText` #B85C2E — the "班" badge label. */
    val WORK_TEXT = 0xFFB85C2E.toInt()

    val WHITE = 0xFFFFFFFF.toInt()
}
