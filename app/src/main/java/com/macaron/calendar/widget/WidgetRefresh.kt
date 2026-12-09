package com.macaron.calendar.widget

import android.annotation.SuppressLint
import android.app.AlarmManager
import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.os.Build
import java.time.LocalDate
import java.time.ZoneId

/**
 * Repaint and midnight plumbing shared by the three providers and by the app
 * itself.
 *
 * Three safety nets keep the date on the home screen correct:
 * 1. the providers listen for the date/time/locale/boot broadcasts;
 * 2. after every render a "next local midnight + 3 s" alarm is armed and the
 *    receiver behind it repaints and re-arms for the following night;
 * 3. [refreshAll] is called by the app whenever it changes settings or data.
 */
object WidgetRefresh {

    val PROVIDERS = listOf(
        MonthWidget::class.java.name,
        TodayWidget::class.java.name,
        MiniWidget::class.java.name,
    )

    const val ACTION_MIDNIGHT_TICK = "com.macaron.calendar.widget.action.MIDNIGHT_TICK"

    private const val TICK_REQUEST_CODE = 41001
    private const val MIDNIGHT_GRACE_MS = 3_000L

    /**
     * Broadcasts one explicit `ACTION_APPWIDGET_UPDATE` per provider that has
     * placed instances. Explicit broadcasts reach our own `exported=false`
     * receivers, and they do not need the implicit-broadcast exemption.
     */
    fun refreshAll(context: Context) {
        val manager = AppWidgetManager.getInstance(context)
        PROVIDERS.forEach { className ->
            val component = ComponentName(context.packageName, className)
            val ids = runCatching { manager.getAppWidgetIds(component) }.getOrDefault(IntArray(0))
            if (ids.isEmpty()) return@forEach
            context.sendBroadcast(
                Intent(AppWidgetManager.ACTION_APPWIDGET_UPDATE).apply {
                    this.component = component
                    putExtra(AppWidgetManager.EXTRA_APPWIDGET_IDS, ids)
                }
            )
        }
    }

    /** True when at least one widget of any kind is on a home screen. */
    fun hasWidgets(context: Context): Boolean {
        val manager = AppWidgetManager.getInstance(context)
        return PROVIDERS.any { className ->
            runCatching { manager.getAppWidgetIds(ComponentName(context.packageName, className)) }
                .getOrDefault(IntArray(0))
                .isNotEmpty()
        }
    }

    /**
     * Arms the next "local midnight + 3 s" tick. Exact when the platform lets
     * us (SCHEDULE_EXACT_ALARM); otherwise inexact, which still lands around
     * midnight thanks to the clock-change broadcasts above.
     */
    @SuppressLint("ScheduleExactAlarm")
    fun scheduleMidnight(context: Context) {
        val alarmManager = context.getSystemService(AlarmManager::class.java) ?: return
        val pending = tickPendingIntent(context)
        runCatching { alarmManager.cancel(pending) }
        val at = nextMidnightMillis()
        try {
            if (exactAlarmsAllowed(alarmManager)) {
                alarmManager.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pending)
            } else {
                alarmManager.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pending)
            }
        } catch (security: SecurityException) {
            runCatching { alarmManager.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pending) }
        }
    }

    fun cancelMidnight(context: Context) {
        val alarmManager = context.getSystemService(AlarmManager::class.java) ?: return
        runCatching { alarmManager.cancel(tickPendingIntent(context)) }
    }

    /** Epoch millis of the first local midnight after [now], plus the grace. */
    internal fun nextMidnightMillis(
        now: LocalDate = LocalDate.now(),
        zone: ZoneId = ZoneId.systemDefault(),
    ): Long = now.plusDays(1).atStartOfDay(zone).toInstant().toEpochMilli() + MIDNIGHT_GRACE_MS

    /** System broadcasts that can change what the widgets must print. */
    internal fun isClockChange(action: String?): Boolean = when (action) {
        Intent.ACTION_DATE_CHANGED,
        Intent.ACTION_TIME_CHANGED,
        Intent.ACTION_TIMEZONE_CHANGED,
        Intent.ACTION_BOOT_COMPLETED,
        Intent.ACTION_LOCALE_CHANGED,
        Intent.ACTION_MY_PACKAGE_REPLACED,
        -> true

        else -> false
    }

    private fun exactAlarmsAllowed(alarmManager: AlarmManager): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarmManager.canScheduleExactAlarms()

    private fun tickPendingIntent(context: Context): PendingIntent =
        PendingIntent.getBroadcast(
            context,
            TICK_REQUEST_CODE,
            Intent(context, WidgetTickReceiver::class.java).setAction(ACTION_MIDNIGHT_TICK),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
}
