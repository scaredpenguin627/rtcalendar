package com.macaron.calendar

/**
 * Back-button bridge: the UI stack lives in Rust, so the activity asks it first
 * and only finishes itself when the calendar root says "nothing to go back to".
 */
object NativeBack {
    init {
        System.loadLibrary("rtapp")
    }

    /** true = Rust consumed the back press; false = let the system finish us. */
    @JvmStatic
    external fun onBack(): Boolean
}
