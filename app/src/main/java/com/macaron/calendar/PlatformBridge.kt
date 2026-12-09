package com.macaron.calendar

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.provider.OpenableColumns
import android.widget.Toast
import com.macaron.calendar.notify.ReminderNotifier
import com.macaron.calendar.notify.ReminderPlanner
import com.macaron.calendar.notify.ReminderScheduler
import com.macaron.calendar.widget.WidgetRefresh
import java.io.File
import java.lang.ref.WeakReference
import java.util.Collections

/**
 * The JNI face of the platform layer.
 *
 * Rust owns the UI and all calendar maths; it reaches the Android side through
 * these static methods only:
 *
 * ```
 * install(Landroid/content/Context;)V
 * filesDir()Ljava/lang/String;
 * refreshWidgets()V
 * toast(Ljava/lang/String;)V
 * scheduleReminder(JJLjava/lang/String;Ljava/lang/String;)Z
 * notifyNow(JLjava/lang/String;Ljava/lang/String;)V
 * cancelAllReminders()V
 * notificationsEnabled()Z
 * exactAlarmAllowed()Z
 * openNotificationSettings()V
 * openExactAlarmSettings()V
 * requestFilePicker(Ljava/lang/String;I)Z
 * ```
 *
 * [install] is called from the activity's `onCreate`; everything that needs a
 * `Context` uses the stored application context, so it keeps working after the
 * activity is gone (alarms, widget refreshes).
 */
object PlatformBridge {

    private const val STATE_DIR = "state"
    private const val IMPORT_TEXT = "import-picked.txt"
    private const val IMPORT_NAME = "import-picked.name"

    @Volatile
    private var appContext: Context? = null

    @Volatile
    private var activityRef: WeakReference<Activity>? = null

    /** Request codes of the SAF pickers we started and still expect a result for. */
    private val safRequestCodes: MutableSet<Int> = Collections.synchronizedSet(mutableSetOf())

    // ------------------------------------------------------------- lifecycle

    /** Called once from the activity; only the application context is kept. */
    @JvmStatic
    fun install(context: Context) {
        appContext = context.applicationContext
    }

    /** Called by [NativeHostActivity] so the file picker has an activity to use. */
    @JvmStatic
    fun attachActivity(activity: Activity) {
        activityRef = WeakReference(activity)
        install(activity.applicationContext)
    }

    @JvmStatic
    fun detachActivity(activity: Activity) {
        if (activityRef?.get() === activity) activityRef = null
    }

    // ------------------------------------------------------------ files / UI

    @JvmStatic
    fun filesDir(): String = context()?.filesDir?.absolutePath.orEmpty()

    /** Ask for a holiday refresh; runs on a background thread (no-op when offline). */
    @JvmStatic
    fun maybeUpdateHolidays(force: Boolean) {
        context()?.let { HolidayUpdater.maybeUpdate(it, force) }
    }

    @JvmStatic
    fun refreshWidgets() {
        context()?.let { WidgetRefresh.refreshAll(it) }
    }

    @JvmStatic
    fun toast(text: String) {
        val context = context() ?: return
        val message = text.ifBlank { "" }
        Handler(Looper.getMainLooper()).post {
            runCatching { Toast.makeText(context, message, Toast.LENGTH_SHORT).show() }
        }
    }

    // -------------------------------------------------------------- reminders

    @JvmStatic
    fun scheduleReminder(
        eventId: Long,
        triggerAtMillis: Long,
        title: String,
        body: String,
    ): Boolean {
        val context = context() ?: return false
        return ReminderPlanner.schedule(context, eventId, triggerAtMillis, title, body)
    }

    @JvmStatic
    fun notifyNow(eventId: Long, title: String, body: String) {
        context()?.let { ReminderNotifier.post(it, eventId, title, body) }
    }

    /**
     * Overload the Rust shell actually calls today (`rtapp/src/platform.rs`):
     * it only has a title and a body, so the notification id falls back to 0.
     */
    @JvmStatic
    fun notifyNow(title: String, body: String) {
        notifyNow(0L, title, body)
    }

    @JvmStatic
    fun cancelAllReminders() {
        context()?.let { ReminderPlanner.cancelAll(it) }
    }

    @JvmStatic
    fun notificationsEnabled(): Boolean =
        context()?.let { ReminderScheduler.notificationsEnabled(it) } ?: false

    @JvmStatic
    fun exactAlarmAllowed(): Boolean =
        context()?.let { ReminderScheduler.exactAlarmAllowed(it) } ?: false

    @JvmStatic
    fun openNotificationSettings() {
        val context = context() ?: return
        runCatching {
            context.startActivity(
                ReminderScheduler.notificationSettingsIntent(context)
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            )
        }
    }

    @JvmStatic
    fun openExactAlarmSettings() {
        val context = context() ?: return
        runCatching {
            context.startActivity(
                ReminderScheduler.exactAlarmSettingsIntent(context)
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            )
        }
    }

    // -------------------------------------------------------------- SAF picker

    /**
     * Opens a document picker. The result lands in [handleActivityResult],
     * which copies the text to `state/import-picked.txt`, writes the display
     * name to `state/import-picked.name` and then calls
     * `Java_com_macaron_calendar_NativeFilePick_onPicked`.
     */
    @JvmStatic
    fun requestFilePicker(mime: String, requestCode: Int): Boolean {
        val context = context() ?: return false
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = mime.ifBlank { "*/*" }
        }
        safRequestCodes.add(requestCode)
        val activity = activityRef?.get()
        if (activity != null) {
            val started = runCatching { activity.startActivityForResult(intent, requestCode) }
            if (started.isSuccess) return true
        }
        // No activity at hand (or it refused): still open the picker, without a result.
        return runCatching {
            context.startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        }.isSuccess
    }

    /**
     * Called by [NativeHostActivity] from `onActivityResult`. Returns true when
     * the request was one of ours. The Rust core is notified after the file is
     * on disk, so it can read it at its own pace.
     */
    @JvmStatic
    fun handleActivityResult(requestCode: Int, resultCode: Int, data: Intent?): Boolean {
        if (!safRequestCodes.remove(requestCode)) return false
        val context = context() ?: return false

        val uri = if (resultCode == Activity.RESULT_OK) data?.data else null
        val ok = uri != null
        var pickedName = ""
        if (uri != null) {
            pickedName = displayName(context, uri)
            runCatching {
                val dir = File(context.filesDir, STATE_DIR)
                dir.mkdirs()
                context.contentResolver.openInputStream(uri)?.use { input ->
                    File(dir, IMPORT_TEXT).outputStream().use { output -> input.copyTo(output) }
                }
                File(dir, IMPORT_NAME).writeText(pickedName, Charsets.UTF_8)
            }
        }
        // Optional JNI notification; ignored when Rust has not bound the symbol yet.
        runCatching { onPicked(requestCode, ok, pickedName) }
        return true
    }

    private fun displayName(context: Context, uri: Uri): String {
        runCatching {
            context.contentResolver
                .query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
                ?.use { cursor ->
                    if (cursor.moveToFirst()) {
                        val index = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                        if (index >= 0) return cursor.getString(index).orEmpty()
                    }
                }
        }
        return uri.lastPathSegment.orEmpty()
    }

    private fun context(): Context? = appContext
}
