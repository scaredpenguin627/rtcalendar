package com.macaron.calendar

/**
 * The app window is rendered entirely by Rust (`librtapp.so`, egui).
 *
 * Kotlin exists in this APK only for what Android insists must be JVM classes:
 * home-screen widgets, alarm/notification receivers and the document picker.
 * Lifecycle plumbing lives in [NativeHostActivity].
 */
class MainActivity : NativeHostActivity()
