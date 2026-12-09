package com.macaron.calendar.widget

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * Fires a few seconds after local midnight: repaints every placed widget and
 * arms tomorrow's alarm. This is the fallback for launchers that do not deliver
 * `DATE_CHANGED`, and it is what makes the calendar roll over while the phone
 * sits idle on a desk.
 */
class WidgetTickReceiver : BroadcastReceiver() {

    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != WidgetRefresh.ACTION_MIDNIGHT_TICK) return
        WidgetRefresh.refreshAll(context)
        WidgetRefresh.scheduleMidnight(context)
    }
}
