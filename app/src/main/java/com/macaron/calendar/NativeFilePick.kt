@file:JvmName("NativeFilePick")

package com.macaron.calendar

/**
 * JNI callback into the Rust core after a SAF pick has been consumed.
 *
 * The picked text is already on disk when this is called:
 * `filesDir/state/import-picked.txt` plus `filesDir/state/import-picked.name`,
 * so Rust only needs to read those two files.
 *
 * Rust exports:
 * `Java_com_macaron_calendar_NativeFilePick_onPicked(IZLjava/lang/String;)V`
 *
 * @param requestCode the code passed to [PlatformBridge.requestFilePicker]
 * @param ok          true when the user actually picked a readable document
 * @param name        the document's display name (`""` when cancelled)
 */
external fun onPicked(requestCode: Int, ok: Boolean, name: String)
