package com.macaron.calendar.notify

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import com.macaron.calendar.R

/**
 * The one place that builds and posts a reminder notification. Used by
 * [ReminderReceiver] when an alarm fires and by
 * [com.macaron.calendar.PlatformBridge.notifyNow] when Rust wants to tell the
 * user something immediately.
 *
 * A missing POST_NOTIFICATIONS permission is a normal state: nothing is posted
 * and nothing throws.
 */
internal object ReminderNotifier {

    fun post(context: Context, eventId: Long, title: String, body: String) {
        if (!ReminderScheduler.notificationsEnabled(context)) return
        ReminderScheduler.ensureChannel(context)

        val contentTitle = title.ifBlank { "日程提醒" }
        val contentBody = body.ifBlank { "你有一个日程到点了" }
        val builder = NotificationCompat.Builder(context, ReminderScheduler.CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_notification)
            .setContentTitle(contentTitle)
            .setContentText(contentBody)
            .setStyle(NotificationCompat.BigTextStyle().bigText(contentBody))
            .setAutoCancel(true)
            .setCategory(NotificationCompat.CATEGORY_REMINDER)
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .setShowWhen(true)
            .setWhen(System.currentTimeMillis())
        openApp(context)?.let { builder.setContentIntent(it) }

        runCatching {
            NotificationManagerCompat.from(context)
                .notify(notificationId(eventId), builder.build())
        }
    }

    private fun notificationId(eventId: Long): Int =
        ((eventId xor (eventId ushr 32)).toInt() and 0x7FFFFFFF)

    /** Opens whatever the app's launcher activity currently is. */
    private fun openApp(context: Context): PendingIntent? {
        val launch = context.packageManager.getLaunchIntentForPackage(context.packageName)
            ?: return null
        launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
        return PendingIntent.getActivity(
            context,
            0,
            launch,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }
}
