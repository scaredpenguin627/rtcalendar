package com.macaron.calendar.notify

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * A reminder alarm went off. The title and body were captured when Rust
 * scheduled it, so nothing has to be looked up here; the entry is dropped from
 * the registry and the notification is posted.
 *
 * Repeating events stay alive because Rust pre-schedules the upcoming
 * occurrences (several at a time) through
 * [com.macaron.calendar.PlatformBridge.scheduleReminder].
 */
class ReminderReceiver : BroadcastReceiver() {

    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != ReminderPlanner.ACTION_REMIND) return
        val key = intent.getLongExtra(ReminderPlanner.EXTRA_ALARM_KEY, 0L)
        val eventId = intent.getLongExtra(ReminderPlanner.EXTRA_EVENT_ID, 0L)
        val title = intent.getStringExtra(ReminderPlanner.EXTRA_TITLE).orEmpty()
        val body = intent.getStringExtra(ReminderPlanner.EXTRA_BODY).orEmpty()

        ReminderPlanner.markDelivered(context, key)
        ReminderNotifier.post(context, eventId, title, body)
    }
}
