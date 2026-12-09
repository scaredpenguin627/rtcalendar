package com.macaron.calendar.widget

import android.content.Context
import android.content.Intent
import android.widget.RemoteViews

/**
 * 4x4 month widget: month title, left/right page arrows, weekday header and
 * six week rows with lunar/solar-term/festival text, 休/班 badges and event
 * dots.
 *
 * Paging only moves a widget-private offset (`state/widget.json`); the data
 * itself is whatever the Rust core wrote into `state/calendar.json`.
 */
class MonthWidget : MacaronWidgetProvider() {

    /**
     * One provider covers 2x2 to 4x4: the launcher reports how big the instance
     * is, so a small one gets the compact grid instead of a second widget entry.
     */
    override fun buildViews(context: Context, appWidgetId: Int): RemoteViews {
        val manager = android.appwidget.AppWidgetManager.getInstance(context)
        val options = runCatching { manager.getAppWidgetOptions(appWidgetId) }.getOrNull()
        val width = options?.getInt(android.appwidget.AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH) ?: 250
        return if (width in 1..169) {
            WidgetRender.miniViews(context)
        } else {
            WidgetRender.monthViews(context)
        }
    }

    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            ACTION_PREV_MONTH -> {
                shiftMonth(context, -1)
                return
            }

            ACTION_NEXT_MONTH -> {
                shiftMonth(context, +1)
                return
            }

            ACTION_THIS_MONTH -> {
                WidgetOffsetStore.write(context, 0)
                repaint(context)
                return
            }
        }
        super.onReceive(context, intent)
    }

    private fun shiftMonth(context: Context, delta: Int) {
        WidgetOffsetStore.write(context, WidgetOffsetStore.read(context) + delta)
        repaint(context)
    }

    companion object {
        internal const val ACTION_PREV_MONTH = "com.macaron.calendar.widget.action.PREV_MONTH"
        internal const val ACTION_NEXT_MONTH = "com.macaron.calendar.widget.action.NEXT_MONTH"
        internal const val ACTION_THIS_MONTH = "com.macaron.calendar.widget.action.THIS_MONTH"
    }
}
