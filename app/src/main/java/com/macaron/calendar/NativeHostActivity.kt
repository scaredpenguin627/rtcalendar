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
        requestRuntimePermissionsIfNeeded()
        registerPredictiveBack()
    }

    /**
     * Android 15+ sends back through `OnBackInvokedDispatcher` by default, which
     * never reaches `onBackPressed()`. Without this the day/editor screens would
     * close the whole app instead of going one level up.
     */
    private fun registerPredictiveBack() {
        if (android.os.Build.VERSION.SDK_INT < android.os.Build.VERSION_CODES.TIRAMISU) return
        runCatching {
            onBackInvokedDispatcher.registerOnBackInvokedCallback(
                android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT,
            ) {
                val handled = runCatching { NativeBack.onBack() }.getOrDefault(false)
                if (!handled) finish()
            }
        }
    }

    /**
     * Android 13+ keeps notifications off until the app asks, and Android 17
     * makes INTERNET a user-sensitive permission too (the monthly holiday
     * refresh needs it). The UI is Rust, so the request happens here.
     */
    private fun requestRuntimePermissionsIfNeeded() {
        val wanted = mutableListOf<String>()
        if (android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.TIRAMISU &&
            checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS) !=
            android.content.pm.PackageManager.PERMISSION_GRANTED
        ) {
            wanted.add(android.Manifest.permission.POST_NOTIFICATIONS)
        }
        if (checkSelfPermission(android.Manifest.permission.INTERNET) !=
            android.content.pm.PackageManager.PERMISSION_GRANTED
        ) {
            wanted.add(android.Manifest.permission.INTERNET)
        }
        if (wanted.isNotEmpty()) {
            runCatching { requestPermissions(wanted.toTypedArray(), 2001) }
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
