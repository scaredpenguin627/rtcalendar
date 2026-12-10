package com.macaron.calendar.widget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.res.ColorStateList
import android.os.Build
import android.util.TypedValue
import android.view.View
import android.widget.RemoteViews
import com.macaron.calendar.R
import java.time.DayOfWeek
import java.time.LocalDate
import java.time.YearMonth

/**
 * Builds the [RemoteViews] of the three home-screen widgets from the JSON state
 * in `filesDir/state/` (see [WidgetState]). No calendar maths happens here: the
 * Rust core has already decided the lunar text, the holidays and the event
 * days; this layer only paints them.
 *
 * Rules that hold for every widget:
 * * the card background is its own view (`widget_bg`) and only that view is
 *   faded by `widgetAlpha`, so text is never translucent and the rounded
 *   corners keep their shape;
 * * a month grid always has 42 fixed cells, so a six-week month fits;
 * * `epochDay` is the key for "today" and for event dots;
 * * every colour comes from [WidgetPalette], so the widgets take the wallpaper
 *   palette on Android 12+ and keep the macaron colours below it.
 */
internal object WidgetRender {

    private const val GRID_COLUMNS = 7
    private const val GRID_ROWS = 6
    private const val GRID_CELLS = GRID_COLUMNS * GRID_ROWS

    private const val REQUEST_OPEN_APP = 41_100
    private const val REQUEST_PREV_MONTH = 41_101
    private const val REQUEST_NEXT_MONTH = 41_102
    private const val REQUEST_THIS_MONTH = 41_103

    private const val DATE_SP = 15f
    private const val LARGE_DATE_SP = 17f
    private const val LUNAR_SP = 9f
    private const val BADGE_SP = 8f
    private const val MINI_TITLE_SP = 9.5f
    private const val MINI_DATE_SP = 8.5f
    private const val MINI_DATE_LARGE_SP = 9.5f

    private val MONDAY_FIRST = arrayOf("一", "二", "三", "四", "五", "六", "日")
    private val SUNDAY_FIRST = arrayOf("日", "一", "二", "三", "四", "五", "六")
    private val CN_WEEKDAYS = arrayOf("周一", "周二", "周三", "周四", "周五", "周六", "周日")

    // ------------------------------------------------------------------ month

    /** 4x4 month widget: title, arrows, weekday row and six week rows. */
    fun monthViews(context: Context): RemoteViews {
        val state = WidgetState(context)
        val settings = state.settings
        val large = settings.large
        val palette = WidgetPalette.of(context)
        val views = RemoteViews(context.packageName, R.layout.widget_month)

        val offset = WidgetOffsetStore.read(context)
        val month = YearMonth.now().plusMonths(offset.toLong())
        val document = state.month(month)
        val daysInMonth = month.lengthOfMonth()
        val todayEpochDay = LocalDate.now().toEpochDay()

        val firstWeekday = document?.firstWeekday
            ?: month.atDay(1).dayOfWeek.value
        val startColumn = if (settings.weekStartMonday) {
            firstWeekday - 1
        } else {
            firstWeekday % GRID_COLUMNS
        }

        views.setOnClickPendingIntent(R.id.widget_root, openApp(context))
        views.setOnClickPendingIntent(
            R.id.prev_month,
            monthStep(context, MonthWidget.ACTION_PREV_MONTH, REQUEST_PREV_MONTH),
        )
        views.setOnClickPendingIntent(
            R.id.next_month,
            monthStep(context, MonthWidget.ACTION_NEXT_MONTH, REQUEST_NEXT_MONTH),
        )
        views.setOnClickPendingIntent(
            R.id.today_reset,
            monthStep(context, MonthWidget.ACTION_THIS_MONTH, REQUEST_THIS_MONTH),
        )

        views.setTextViewText(R.id.month_title, monthTitle(month, offset))
        views.setTextColor(
            R.id.month_title,
            if (offset == 0) palette.textPrimary else palette.textSecondary,
        )
        views.setViewVisibility(R.id.today_reset, if (offset == 0) View.GONE else View.VISIBLE)

        // The arrows and the 今 chip carry their colours in the layout, so a
        // wallpaper palette has to repaint them here.
        views.setTextColor(R.id.prev_month, palette.arrowText)
        views.setTextColor(R.id.next_month, palette.arrowText)
        views.setTextColor(R.id.today_reset, palette.restText)
        views.tintBackground(R.id.prev_month, palette.arrowBackground)
        views.tintBackground(R.id.next_month, palette.arrowBackground)
        views.tintBackground(R.id.today_reset, palette.restBackground)

        val labels = weekdayLabels(settings.weekStartMonday)
        WidgetIds.monthWeekday.forEachIndexed { column, id ->
            views.setTextViewText(id, labels[column])
            views.setTextColor(
                id,
                if (isWeekendColumn(column, settings.weekStartMonday)) {
                    palette.weekend
                } else {
                    palette.textSecondary
                },
            )
        }

        cells@ for (index in 0 until GRID_CELLS) {
            val dateId = WidgetIds.monthDate[index]
            val cellBgId = WidgetIds.monthCellBg[index]
            val lunarId = WidgetIds.monthLunar[index]
            val badgeId = WidgetIds.monthBadge[index]
            val dotId = WidgetIds.monthDot[index]

            val dayNumber = index - startColumn + 1
            if (dayNumber < 1 || dayNumber > daysInMonth) {
                // Outside this month: keep the cell empty but clear old state.
                views.setTextViewText(dateId, "")
                views.setViewVisibility(lunarId, View.GONE)
                views.setViewVisibility(badgeId, View.GONE)
                views.setViewVisibility(dotId, View.INVISIBLE)
                views.setInt(cellBgId, "setBackgroundResource", 0)
                continue@cells
            }

            val info = document?.byDay?.get(dayNumber)
            val calendarDate = runCatching { month.atDay(dayNumber) }.getOrNull()
            val epochDay = info?.epochDay ?: calendarDate?.toEpochDay()
            val weekday = info?.weekday ?: calendarDate?.dayOfWeek?.value ?: 1
            val isToday = epochDay != null && epochDay == todayEpochDay

            views.setTextViewText(dateId, dayNumber.toString())
            views.setTextViewTextSize(
                dateId,
                TypedValue.COMPLEX_UNIT_SP,
                if (large) LARGE_DATE_SP else DATE_SP,
            )
            views.setTextColor(
                dateId,
                when {
                    isToday -> palette.onAccent
                    weekday == DayOfWeek.SATURDAY.value || weekday == DayOfWeek.SUNDAY.value ->
                        palette.weekend

                    else -> palette.textPrimary
                },
            )
            views.setInt(cellBgId, "setBackgroundResource", 0)
            views.setInt(
                dateId,
                "setBackgroundResource",
                if (isToday && !large) R.drawable.widget_mini_today else 0,
            )
            if (isToday && !large) {
                val pad = (8 * context.resources.displayMetrics.density).toInt()
                val vpad = (3 * context.resources.displayMetrics.density).toInt()
                views.setViewPadding(dateId, pad, vpad, pad, vpad)
                views.tintBackground(dateId, palette.todayBackground)
            } else {
                views.setViewPadding(dateId, 0, 0, 0, 0)
            }

            val subject = if (settings.showLunar && !large) info?.subject.orEmpty() else ""
            if (subject.isEmpty()) {
                views.setTextViewText(lunarId, "")
                views.setViewVisibility(lunarId, View.GONE)
            } else {
                views.setTextViewText(lunarId, subject)
                views.setTextViewTextSize(lunarId, TypedValue.COMPLEX_UNIT_SP, LUNAR_SP)
                views.setViewVisibility(lunarId, View.VISIBLE)
                views.setTextColor(lunarId, subjectColor(info, palette))
            }

            val holiday = if (settings.showHoliday) info?.holiday else null
            if (holiday == null) {
                views.setViewVisibility(badgeId, View.GONE)
            } else {
                views.setTextViewText(badgeId, if (holiday.off) "休" else "班")
                views.setTextViewTextSize(badgeId, TypedValue.COMPLEX_UNIT_SP, BADGE_SP)
                views.setTextColor(
                    badgeId,
                    if (holiday.off) palette.restText else palette.workText,
                )
                views.setInt(
                    badgeId,
                    "setBackgroundResource",
                    if (holiday.off) R.drawable.widget_pill_mint else R.drawable.widget_pill_work,
                )
                views.tintBackground(
                    badgeId,
                    if (holiday.off) palette.restBackground else palette.workBackground,
                )
            }

            val hasEvents = epochDay != null && settings.showDots && state.hasEvents(epochDay)
            views.setViewVisibility(dotId, if (hasEvents) View.VISIBLE else View.INVISIBLE)
            views.tintBackground(dotId, palette.dot)
        }

        val weeks = ((startColumn + daysInMonth) + 6) / 7
        WidgetIds.monthRows.forEachIndexed { row, id ->
            views.setViewVisibility(id, if (row < weeks) View.VISIBLE else View.GONE)
        }

        views.tintBackground(R.id.widget_bg, palette.card)
        applyBackgroundAlpha(views, settings)
        return views
    }

    // ------------------------------------------------------------------ today

    /** 4x2 today widget: the day number, the date line, lunar/holiday and count. */
    fun todayViews(context: Context): RemoteViews {
        val state = WidgetState(context)
        val settings = state.settings
        val large = settings.large
        val palette = WidgetPalette.of(context)
        val views = RemoteViews(
            context.packageName,
            if (large) R.layout.widget_today_large else R.layout.widget_today,
        )
        val today = LocalDate.now()
        val todayEpochDay = today.toEpochDay()
        val info = state.day(todayEpochDay)

        views.setOnClickPendingIntent(R.id.widget_root, openApp(context))
        views.setTextViewText(R.id.today_day, today.dayOfMonth.toString())
        views.setTextColor(R.id.today_day, palette.accent)
        views.setTextViewText(
            R.id.today_month_week,
            "${today.monthValue}月 · ${CN_WEEKDAYS[today.dayOfWeek.value - 1]}",
        )
        views.setTextColor(R.id.today_month_week, palette.textPrimary)
        views.setTextColor(R.id.today_lunar, palette.textSecondary)

        val parts = buildList {
            if (settings.showHoliday) {
                info?.holiday?.name?.takeIf { it.isNotBlank() }?.let { add(it) }
                info?.festivals?.firstOrNull()?.take(4)?.let { add(it) }
                info?.solarTerm?.take(4)?.let { add(it) }
            }
            if (settings.showLunar) {
                info?.lunarFull?.takeIf { it.isNotBlank() }?.let { add(it) }
            }
        }.distinct()
        if (parts.isEmpty()) {
            views.setTextViewText(R.id.today_lunar, "")
            views.setViewVisibility(R.id.today_lunar, View.GONE)
        } else {
            views.setTextViewText(R.id.today_lunar, parts.joinToString(" · "))
            views.setViewVisibility(R.id.today_lunar, View.VISIBLE)
        }

        val count = state.occurrenceCount(todayEpochDay)
        views.setTextViewText(
            R.id.today_extra,
            if (count == 0) "今天没有日程" else "今天 $count 个日程",
        )
        views.setTextColor(
            R.id.today_extra,
            if (count == 0) palette.textSecondary else palette.accent,
        )
        if (count > 0) {
            val line = if (parts.isEmpty()) {
                "$count 个日程"
            } else {
                "${parts.joinToString(" · ")} · $count 个日程"
            }
            views.setTextViewText(R.id.today_lunar, line)
            views.setViewVisibility(R.id.today_lunar, View.VISIBLE)
        }

        // Current week strip: seven numbers, today filled.
        val weekStart = if (settings.weekStartMonday) {
            today.minusDays((today.dayOfWeek.value - 1).toLong())
        } else {
            today.minusDays((today.dayOfWeek.value % 7).toLong())
        }
        WidgetIds.todayWeek.forEachIndexed { index, id ->
            val date = weekStart.plusDays(index.toLong())
            val isToday = date == today
            views.setTextViewText(id, date.dayOfMonth.toString())
            views.setTextColor(
                id,
                when {
                    isToday -> palette.onAccent
                    date.dayOfWeek.value == DayOfWeek.SATURDAY.value ||
                        date.dayOfWeek.value == DayOfWeek.SUNDAY.value -> palette.weekend

                    else -> palette.textPrimary
                },
            )
            views.setInt(
                id,
                "setBackgroundResource",
                if (isToday) R.drawable.widget_mini_today else 0,
            )
            if (isToday) views.tintBackground(id, palette.todayBackground)
        }

        views.tintBackground(R.id.widget_bg, palette.card)
        applyBackgroundAlpha(views, settings)
        return views
    }

    private fun subjectColor(info: WidgetDayInfo?, palette: WidgetPalette): Int =
        when (info?.subjectKind) {
            SubjectKind.TERM -> palette.term
            SubjectKind.CHINESE -> palette.cnFestival
            SubjectKind.FOREIGN -> palette.foreignFestival
            else -> palette.textSecondary
        }

    // ------------------------------------------------------------------- mini

    /** 2x2 mini month widget: compact title, weekday initials, 6x7 numbers. */
    fun miniViews(context: Context): RemoteViews {
        val state = WidgetState(context)
        val settings = state.settings
        val large = settings.large
        val palette = WidgetPalette.of(context)
        val views = RemoteViews(context.packageName, R.layout.widget_mini)
        val month = YearMonth.now()
        val document = state.month(month)
        val daysInMonth = month.lengthOfMonth()
        val todayEpochDay = LocalDate.now().toEpochDay()

        val firstWeekday = document?.firstWeekday
            ?: month.atDay(1).dayOfWeek.value
        val startColumn = if (settings.weekStartMonday) {
            firstWeekday - 1
        } else {
            firstWeekday % GRID_COLUMNS
        }

        views.setOnClickPendingIntent(R.id.widget_root, openApp(context))
        val weeks = ((startColumn + daysInMonth) + 6) / 7
        WidgetIds.miniRows.forEachIndexed { row, id ->
            views.setViewVisibility(id, if (row < weeks) View.VISIBLE else View.GONE)
        }

        views.setTextViewText(R.id.mini_title, "${month.monthValue}月")
        views.setTextColor(R.id.mini_title, palette.textPrimary)
        views.setTextViewTextSize(
            R.id.mini_title,
            TypedValue.COMPLEX_UNIT_SP,
            if (large) 11f else MINI_TITLE_SP,
        )

        val labels = weekdayLabels(settings.weekStartMonday)
        WidgetIds.miniWeekday.forEachIndexed { column, id ->
            views.setTextViewText(id, labels[column])
            views.setTextColor(
                id,
                if (isWeekendColumn(column, settings.weekStartMonday)) {
                    palette.weekend
                } else {
                    palette.textSecondary
                },
            )
        }

        WidgetIds.miniDate.forEachIndexed { index, id ->
            views.setTextViewTextSize(
                id,
                TypedValue.COMPLEX_UNIT_SP,
                if (large) MINI_DATE_LARGE_SP else MINI_DATE_SP,
            )
            val dayNumber = index - startColumn + 1
            if (dayNumber < 1 || dayNumber > daysInMonth) {
                views.setTextViewText(id, "")
                views.setInt(id, "setBackgroundResource", 0)
                return@forEachIndexed
            }
            val info = document?.byDay?.get(dayNumber)
            val calendarDate = runCatching { month.atDay(dayNumber) }.getOrNull()
            val epochDay = info?.epochDay ?: calendarDate?.toEpochDay()
            val weekday = info?.weekday ?: calendarDate?.dayOfWeek?.value ?: 1
            val isToday = epochDay != null && epochDay == todayEpochDay

            views.setTextViewText(id, dayNumber.toString())
            views.setTextColor(
                id,
                when {
                    isToday -> palette.onAccent
                    weekday == DayOfWeek.SATURDAY.value || weekday == DayOfWeek.SUNDAY.value ->
                        palette.weekend

                    else -> palette.textPrimary
                },
            )
            views.setInt(
                id,
                "setBackgroundResource",
                if (isToday) R.drawable.widget_mini_today else 0,
            )
            if (isToday) views.tintBackground(id, palette.todayBackground)
        }

        views.tintBackground(R.id.widget_bg, palette.card)
        applyBackgroundAlpha(views, settings)
        return views
    }

    // ---------------------------------------------------------------- shared

    /**
     * Repaints the background of [id] with a wallpaper tone. The shape still
     * comes from the drawable the layout (or an earlier call) put there, so the
     * rounded corners survive; a null [color] leaves the fixed palette alone.
     */
    private fun RemoteViews.tintBackground(id: Int, color: Int?) {
        if (color == null || Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return
        setColorStateList(id, "setBackgroundTintList", ColorStateList.valueOf(color))
    }

    /**
     * Repaints every instance of [provider] and re-arms the midnight alarm.
     * Providers call this for clock-change broadcasts; the update itself stays
     * in [AppWidgetManager] so no extra broadcast is sent.
     */
    fun updateAll(context: Context, provider: Class<*>, build: (Int) -> RemoteViews) {
        val manager = AppWidgetManager.getInstance(context)
        val ids = runCatching { manager.getAppWidgetIds(ComponentName(context, provider)) }
            .getOrDefault(IntArray(0))
        ids.forEach { id ->
            runCatching { manager.updateAppWidget(id, build(id)) }
        }
        WidgetRefresh.scheduleMidnight(context)
    }

    /**
     * Fades only the card behind the content. The "大字" style is defined as
     * having no card at all, so it always renders the background fully
     * transparent; the text is never touched by this.
     */
    private fun applyBackgroundAlpha(views: RemoteViews, settings: WidgetSettings) {
        val alpha = if (settings.large) {
            0f
        } else {
            (settings.widgetAlpha / 100f).coerceIn(0f, 1f)
        }
        views.setFloat(R.id.widget_bg, "setAlpha", alpha)
    }

    private fun monthTitle(month: YearMonth, offset: Int): String =
        if (offset == 0) "${month.monthValue}月" else "${month.year}年${month.monthValue}月"

    private fun weekdayLabels(weekStartMonday: Boolean): Array<String> =
        if (weekStartMonday) MONDAY_FIRST else SUNDAY_FIRST

    private fun isWeekendColumn(column: Int, weekStartMonday: Boolean): Boolean =
        if (weekStartMonday) column >= 5 else column == 0 || column == GRID_COLUMNS - 1

    /** Opens whatever the app's launcher activity currently is (NativeActivity). */
    private fun openApp(context: Context): PendingIntent? {
        val launch = context.packageManager.getLaunchIntentForPackage(context.packageName)
            ?: return null
        launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
        return PendingIntent.getActivity(
            context,
            REQUEST_OPEN_APP,
            launch,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    private fun monthStep(context: Context, action: String, requestCode: Int): PendingIntent =
        PendingIntent.getBroadcast(
            context,
            requestCode,
            Intent(context, MonthWidget::class.java).setAction(action),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
}
