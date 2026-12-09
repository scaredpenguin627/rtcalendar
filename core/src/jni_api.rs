//! JNI boundary. Keep this file thin: marshalling only.
//!
//! The five exported symbols and their signatures are fixed by the Kotlin side
//! (`com.macaron.calendar.engine.NativeCalendar`) and must not change. All the
//! logic lives in [`crate::api`]; a malformed argument is answered with a JSON
//! `{"ok":false,"error":…}` string instead of a panic.

use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;

fn reply(env: &mut JNIEnv, payload: String) -> jstring {
    match env.new_string(payload) {
        Ok(s) => s.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_macaron_calendar_engine_NativeCalendar_version(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    reply(&mut env, crate::api::version_json())
}

#[no_mangle]
pub extern "system" fn Java_com_macaron_calendar_engine_NativeCalendar_dayInfo(
    mut env: JNIEnv,
    _class: JClass,
    year: i32,
    month: i32,
    day: i32,
) -> jstring {
    reply(&mut env, crate::api::day_info_json(year, month, day))
}

#[no_mangle]
pub extern "system" fn Java_com_macaron_calendar_engine_NativeCalendar_monthInfo(
    mut env: JNIEnv,
    _class: JClass,
    year: i32,
    month: i32,
) -> jstring {
    reply(&mut env, crate::api::month_info_json(year, month))
}

#[no_mangle]
pub extern "system" fn Java_com_macaron_calendar_engine_NativeCalendar_expandOccurrences(
    mut env: JNIEnv,
    _class: JClass,
    spec_json: JString,
    from_epoch_day: i64,
    limit: i32,
) -> jstring {
    let spec: String = env
        .get_string(&spec_json)
        .map(|s| s.into())
        .unwrap_or_default();
    reply(
        &mut env,
        crate::api::expand_occurrences_json(&spec, from_epoch_day, limit),
    )
}

/// Cheap round-trip used by the integration smoke test.
#[no_mangle]
pub extern "system" fn Java_com_macaron_calendar_engine_NativeCalendar_echo(
    mut env: JNIEnv,
    _class: JClass,
    text: JString,
) -> jstring {
    let value: String = env
        .get_string(&text)
        .map(|s| s.into())
        .unwrap_or_default();
    reply(&mut env, format!("rtcore:{value}"))
}
