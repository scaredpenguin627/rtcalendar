package com.macaron.calendar.notify

import android.annotation.SuppressLint
import android.app.AlarmManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import org.json.JSONArray
import org.json.JSONObject
import java.io.File

/**
 * Absolute-time alarm plumbing.
 *
 * The Rust core decides *when* a reminder is due (it owns the repeat rules) and
 * calls [com.macaron.calendar.PlatformBridge.scheduleReminder]; this class only
 * talks to `AlarmManager` and keeps a registry in `state/alarms.json` so that a
 * reboot, an app update or a clock change can re-arm every pending reminder
 * without Rust running.
 *
 * One alarm per `(eventId, triggerAtMillis)`, so Rust may pre-schedule several
 * upcoming occurrences of the same repeating event; each fires once on its own.
 */
object ReminderPlanner {

    const val ACTION_REMIND = "com.macaron.calendar.notify.action.REMIND"
    const val EXTRA_EVENT_ID = "extra_event_id"
    const val EXTRA_ALARM_KEY = "extra_alarm_key"
    const val EXTRA_TRIGGER_AT = "extra_trigger_at"
    const val EXTRA_TITLE = "extra_title"
    const val EXTRA_BODY = "extra_body"

    private const val STATE_DIR = "state"
    private const val REGISTRY_FILE = "alarms.json"

    /** A trigger this close to "now" counts as already fired. */
    private const val CLOCK_SLOP_MS = 1_000L

    internal data class PlannedAlarm(
        val key: Long,
        val eventId: Long,
        val triggerAtMillis: Long,
        val title: String,
        val body: String,
    )

    /**
     * Registers the alarm and persists it. Returns false when the moment has
     * already passed or nothing could be written, so Rust can fall back to
     * [notifyNow].
     */
    fun schedule(
        context: Context,
        eventId: Long,
        triggerAtMillis: Long,
        title: String,
        body: String,
    ): Boolean {
        if (triggerAtMillis <= System.currentTimeMillis() + CLOCK_SLOP_MS) return false
        val alarm = PlannedAlarm(
            key = alarmKey(eventId, triggerAtMillis),
            eventId = eventId,
            triggerAtMillis = triggerAtMillis,
            title = title,
            body = body,
        )
        return runCatching {
            persist(context, read(context).filterNot { it.key == alarm.key } + alarm)
            arm(context, alarm)
        }.isSuccess
    }

    /** Drops every armed reminder (used when Rust clears the calendar). */
    fun cancelAll(context: Context) {
        runCatching {
            val alarmManager = context.getSystemService(AlarmManager::class.java)
            read(context).forEach { alarm ->
                if (alarmManager != null) {
                    runCatching { alarmManager.cancel(pendingIntent(context, alarm.key)) }
                }
            }
            persist(context, emptyList())
        }
    }

    /**
     * Re-arms everything still in the future and forgets past entries. Called
     * from [BootReceiver] and by [ReminderScheduler.rescheduleAll].
     */
    fun restore(context: Context) {
        runCatching {
            val now = System.currentTimeMillis()
            val pending = read(context).filter { it.triggerAtMillis > now + CLOCK_SLOP_MS }
            pending.forEach { alarm -> runCatching { arm(context, alarm) } }
            persist(context, pending)
        }
    }

    /** The alarm just fired; drop it from the registry. */
    fun markDelivered(context: Context, key: Long) {
        if (key == 0L) return
        runCatching {
            val alarms = read(context)
            if (alarms.none { it.key == key }) return@runCatching
            persist(context, alarms.filterNot { it.key == key })
        }
    }

    /** Kept for the public [ReminderScheduler] surface. */
    fun rescheduleAll(context: Context) = restore(context)

    // -------------------------------------------------------------- internals

    @SuppressLint("ScheduleExactAlarm")
    private fun arm(context: Context, alarm: PlannedAlarm) {
        val alarmManager = context.getSystemService(AlarmManager::class.java) ?: return
        val pending = pendingIntent(context, alarm.key, alarm)
        try {
            if (exactAlarmsAllowed(alarmManager)) {
                alarmManager.setExactAndAllowWhileIdle(
                    AlarmManager.RTC_WAKEUP,
                    alarm.triggerAtMillis,
                    pending,
                )
            } else {
                // No SCHEDULE_EXACT_ALARM: inexact, but still allowed in doze.
                alarmManager.setAndAllowWhileIdle(
                    AlarmManager.RTC_WAKEUP,
                    alarm.triggerAtMillis,
                    pending,
                )
            }
        } catch (security: SecurityException) {
            runCatching {
                alarmManager.setAndAllowWhileIdle(
                    AlarmManager.RTC_WAKEUP,
                    alarm.triggerAtMillis,
                    pending,
                )
            }
        }
    }

    /**
     * The alarm identity is (action, component, request code); extras are not
     * part of it, so cancelling only needs the key.
     */
    private fun pendingIntent(
        context: Context,
        key: Long,
        alarm: PlannedAlarm? = null,
    ): PendingIntent {
        val intent = Intent(context, ReminderReceiver::class.java).apply {
            action = ACTION_REMIND
            if (alarm != null) {
                putExtra(EXTRA_ALARM_KEY, alarm.key)
                putExtra(EXTRA_EVENT_ID, alarm.eventId)
                putExtra(EXTRA_TRIGGER_AT, alarm.triggerAtMillis)
                putExtra(EXTRA_TITLE, alarm.title)
                putExtra(EXTRA_BODY, alarm.body)
            }
        }
        return PendingIntent.getBroadcast(
            context,
            requestCode(key),
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    /** Stable identity of one reminder instance. */
    internal fun alarmKey(eventId: Long, triggerAtMillis: Long): Long =
        (eventId * 1_000_003L) xor triggerAtMillis

    /** Always-positive request code derived from the alarm key. */
    internal fun requestCode(key: Long): Int =
        ((key xor (key ushr 32)).toInt() and 0x7FFFFFFF)

    private fun registryFile(context: Context): File =
        File(File(context.filesDir, STATE_DIR), REGISTRY_FILE)

    private fun read(context: Context): List<PlannedAlarm> {
        val file = registryFile(context)
        if (!file.isFile) return emptyList()
        val text = runCatching { file.readText(Charsets.UTF_8) }
            .getOrNull()
            ?.trim()
            .orEmpty()
        if (text.isEmpty()) return emptyList()
        val array = runCatching { JSONObject(text).optJSONArray("alarms") }
            .getOrNull()
            ?: runCatching { JSONArray(text) }.getOrNull()
            ?: return emptyList()
        val result = ArrayList<PlannedAlarm>(array.length())
        for (index in 0 until array.length()) {
            val item = array.optJSONObject(index) ?: continue
            val key = item.optLong("key", 0L)
            val triggerAtMillis = item.optLong("triggerAtMillis", 0L)
            if (key == 0L || triggerAtMillis <= 0L) continue
            result += PlannedAlarm(
                key = key,
                eventId = item.optLong("eventId", 0L),
                triggerAtMillis = triggerAtMillis,
                title = item.optString("title"),
                body = item.optString("body"),
            )
        }
        return result
    }

    private fun persist(context: Context, alarms: List<PlannedAlarm>) {
        runCatching {
            val file = registryFile(context)
            file.parentFile?.mkdirs()
            val array = JSONArray()
            alarms.forEach { alarm ->
                array.put(
                    JSONObject()
                        .put("key", alarm.key)
                        .put("eventId", alarm.eventId)
                        .put("triggerAtMillis", alarm.triggerAtMillis)
                        .put("title", alarm.title)
                        .put("body", alarm.body)
                )
            }
            val root = JSONObject()
                .put("alarms", array)
                .put("updatedAt", System.currentTimeMillis())
            file.writeText(root.toString(), Charsets.UTF_8)
        }
    }

    private fun exactAlarmsAllowed(alarmManager: AlarmManager): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarmManager.canScheduleExactAlarms()
}
