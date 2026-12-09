package com.macaron.calendar.notify

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import com.macaron.calendar.widget.WidgetRefresh

/**
 * Alarms do not survive a reboot, an app update or a clock change, so those
 * moments re-arm every reminder from `state/alarms.json` and repaint every
 * placed widget. No Rust code has to be running for this.
 */
class BootReceiver : BroadcastReceiver() {

    override fun onReceive(context: Context, intent: Intent) {
        if (!isRelevant(intent.action)) return
        ReminderPlanner.restore(context)
        WidgetRefresh.refreshAll(context)
        WidgetRefresh.scheduleMidnight(context)
    }

    private fun isRelevant(action: String?): Boolean = when (action) {
        Intent.ACTION_BOOT_COMPLETED,
        Intent.ACTION_MY_PACKAGE_REPLACED,
        Intent.ACTION_TIME_CHANGED,
        Intent.ACTION_TIMEZONE_CHANGED,
        ACTION_EXACT_ALARM_PERMISSION_CHANGED,
        -> true

        else -> false
    }

    private companion object {
        /**
         * `AlarmManager.ACTION_SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED`
         * (API 31+). Spelled out so the app also runs on API 26..30, where the
         * broadcast never arrives.
         */
        const val ACTION_EXACT_ALARM_PERMISSION_CHANGED =
            "android.app.action.SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED"
    }
}
