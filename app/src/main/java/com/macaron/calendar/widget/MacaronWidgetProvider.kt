package com.macaron.calendar.widget

import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.Context
import android.content.Intent
import android.widget.RemoteViews

/**
 * Shared behaviour of the three macaron widgets: render on update, repaint on
 * every system broadcast that can change the printed date, and keep the
 * midnight alarm armed while at least one instance is on a home screen.
 *
 * Subclasses only provide the [RemoteViews] factory (and, for the month grid,
 * the arrow actions).
 */
abstract class MacaronWidgetProvider : AppWidgetProvider() {

    protected abstract fun buildViews(context: Context, appWidgetId: Int): RemoteViews

    override fun onUpdate(
        context: Context,
        appWidgetManager: AppWidgetManager,
        appWidgetIds: IntArray,
    ) {
        if (appWidgetIds.isEmpty()) {
            WidgetRefresh.scheduleMidnight(context)
            return
        }
        appWidgetIds.forEach { id ->
            appWidgetManager.updateAppWidget(id, buildViews(context, id))
        }
        WidgetRefresh.scheduleMidnight(context)
    }

    override fun onEnabled(context: Context) {
        WidgetRefresh.scheduleMidnight(context)
    }

    override fun onDisabled(context: Context) {
        // The platform calls this for the last instance of this provider only.
        if (!WidgetRefresh.hasWidgets(context)) WidgetRefresh.cancelMidnight(context)
    }

    override fun onReceive(context: Context, intent: Intent) {
        if (WidgetRefresh.isClockChange(intent.action)) {
            repaint(context)
            return
        }
        super.onReceive(context, intent)
    }

    /** Redraws every placed instance of *this* provider, then re-arms midnight. */
    protected fun repaint(context: Context) {
        WidgetRender.updateAll(context, javaClass) { id -> buildViews(context, id) }
    }
}
