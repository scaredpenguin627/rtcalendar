package com.macaron.calendar.widget

import android.content.Context
import android.widget.RemoteViews

/**
 * 2x2 mini month widget: compact title, weekday initials and a 6x7 number grid
 * with today on an accent pill.
 */
class MiniWidget : MacaronWidgetProvider() {

    override fun buildViews(context: Context): RemoteViews = WidgetRender.miniViews(context)
}
