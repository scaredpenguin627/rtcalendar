package com.macaron.calendar.widget

import android.content.Context
import android.widget.RemoteViews

/**
 * 4x2 today widget: oversized day number, "12月 · 周三", the lunar/holiday line
 * and how many events today holds.
 */
class TodayWidget : MacaronWidgetProvider() {

    override fun buildViews(context: Context, appWidgetId: Int): RemoteViews =
        WidgetRender.todayViews(context)
}
