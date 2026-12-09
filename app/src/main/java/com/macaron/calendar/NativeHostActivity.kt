package com.macaron.calendar

import android.app.NativeActivity
import android.content.Intent
import android.os.Bundle
import com.macaron.calendar.notify.ReminderScheduler

/**
 * `android.app.NativeActivity` with the platform plumbing the Rust shell cannot
 * do itself:
 *
 * * installs the application context into [PlatformBridge];
 * * keeps the current activity so the SAF picker can be launched with a result;
 * * hands the SAF result back to [PlatformBridge] (file copy + JNI notify);
 * * makes sure the reminder notification channel exists.
 *
 * The manifest activity needs `android.app.lib_name` = the Rust library name and
 * keeps the LAUNCHER intent filter; `MainActivity` is expected to extend this
 * class.
 */
open class NativeHostActivity : NativeActivity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        // Install the bridge before the Rust side gets onCreate: it may already
        // call back into PlatformBridge while starting up.
        PlatformBridge.install(applicationContext)
        PlatformBridge.attachActivity(this)
        super.onCreate(savedInstanceState)
        runCatching { ReminderScheduler.ensureChannel(this) }
        requestNotificationPermissionIfNeeded()
    }

    /**
     * Android 13+ keeps notifications off until the app asks. The UI is Rust,
     * so the request has to happen here or reminders would never show.
     */
    private fun requestNotificationPermissionIfNeeded() {
        if (android.os.Build.VERSION.SDK_INT < android.os.Build.VERSION_CODES.TIRAMISU) return
        val granted = checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS) ==
            android.content.pm.PackageManager.PERMISSION_GRANTED
        if (!granted) {
            runCatching {
                requestPermissions(arrayOf(android.Manifest.permission.POST_NOTIFICATIONS), 2001)
            }
        }
    }

    override fun onResume() {
        super.onResume()
        PlatformBridge.attachActivity(this)
    }

    override fun onDestroy() {
        PlatformBridge.detachActivity(this)
        super.onDestroy()
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        // Copy the document first, then let the native side dispatch on it.
        runCatching { PlatformBridge.handleActivityResult(requestCode, resultCode, data) }
        super.onActivityResult(requestCode, resultCode, data)
    }

    @Deprecated("The Rust UI owns the back stack; see NativeBack")
    override fun onBackPressed() {
        val handled = runCatching { NativeBack.onBack() }.getOrDefault(false)
        if (handled) return
        @Suppress("DEPRECATION")
        super.onBackPressed()
    }
}
