p = r'app/src/main/java/com/macaron/calendar/widget/WidgetRender.kt'
lines = open(p, encoding='utf-8').read().split('\n')
# replace lines 233..241 (1-based) with the week strip + lunar suffix
start = 232
end = 241
new = '''        val count = state.occurrenceCount(todayEpochDay)
        if (count > 0) {
            val line = viewsText(parts.joinToString(" · ")) + " · $count 个日程"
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
                    isToday -> WidgetPalette.WHITE
                    date.dayOfWeek.value == DayOfWeek.SATURDAY.value ||
                        date.dayOfWeek.value == DayOfWeek.SUNDAY.value -> WidgetPalette.WEEKEND
                    else -> WidgetPalette.TEXT_PRIMARY
                },
            )
            views.setInt(
                id,
                "setBackgroundResource",
                if (isToday) R.drawable.widget_mini_today else 0,
            )
        }'''.split('\n')
lines[start:end] = new
open(p, 'w', encoding='utf-8').write('\n'.join(lines))
print('replaced')
