//! The thin bridge to the Kotlin shim. Everything Android forces into the JVM
//! (notifications, alarms, SAF picker, system settings) is reached through
//! `com.macaron.calendar.PlatformBridge`.
//!
//! Two Android details matter here:
//!
//! * `FindClass` on the native thread only sees the boot classpath, so the
//!   bridge class is resolved through the Activity's own class loader once and
//!   cached as a global reference.
//! * every failed JNI call is cleared, otherwise the pending exception makes
//!   ART abort the process on the next JNI call.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static BACK_REQUESTED: AtomicBool = AtomicBool::new(false);
static CAN_GO_BACK: AtomicBool = AtomicBool::new(false);

/// Called by the Kotlin activity when the system back button is pressed.
/// Returns whether the app handled it (true) or should exit (false).
pub fn request_back() -> bool {
    BACK_REQUESTED.store(true, Ordering::SeqCst);
    CAN_GO_BACK.load(Ordering::SeqCst)
}

pub fn take_back_request() -> bool {
    BACK_REQUESTED.swap(false, Ordering::SeqCst)
}

pub fn set_back_available(can: bool) {
    CAN_GO_BACK.store(can, Ordering::SeqCst);
}

pub fn can_go_back() -> bool {
    CAN_GO_BACK.load(Ordering::SeqCst)
}

/// A file the user picked in the system document picker.
#[derive(Clone, Debug)]
pub struct PickedFile {
    pub name: String,
    pub text: String,
}

static PICKED: Mutex<Option<PickedFile>> = Mutex::new(None);

/// The document picker result. `PlatformBridge` (Kotlin) copies the chosen
/// document to `state/import-picked.txt` + `.name`; we pick it up here instead
/// of pushing a large string through JNI.
pub fn take_picked_file() -> Option<PickedFile> {
    if let Some(file) = PICKED.lock().ok().and_then(|mut slot| slot.take()) {
        return Some(file);
    }
    let dir = imp::files_dir().join("state");
    let text_path = dir.join("import-picked.txt");
    if !text_path.is_file() {
        return None;
    }
    let text = std::fs::read_to_string(&text_path).ok()?;
    let name = std::fs::read_to_string(dir.join("import-picked.name"))
        .unwrap_or_else(|_| "导入文件".to_owned())
        .trim()
        .to_owned();
    let _ = std::fs::remove_file(&text_path);
    let _ = std::fs::remove_file(dir.join("import-picked.name"));
    Some(PickedFile {
        name: if name.is_empty() { "导入文件".to_owned() } else { name },
        text,
    })
}

pub fn put_picked_file(file: PickedFile) {
    if let Ok(mut slot) = PICKED.lock() {
        *slot = Some(file);
    }
}

#[cfg(target_os = "android")]
mod imp {
    use super::PickedFile;
    use android_activity::AndroidApp;
    use jni::objects::{GlobalRef, JClass, JObject, JString, JValue};
    use jni::sys::jobject;
    use jni::{JavaVM, JNIEnv};
    use std::sync::OnceLock;

    const BRIDGE: &str = "com.macaron.calendar.PlatformBridge";

    static APP: OnceLock<AndroidApp> = OnceLock::new();
    static BRIDGE_CLASS: OnceLock<GlobalRef> = OnceLock::new();

    pub fn init(app: &AndroidApp) {
        let _ = APP.set(app.clone());
        // Resolve and cache the bridge class while we can still reach the
        // Activity's class loader; doing it lazily is fine too, but this makes
        // the first UI frame cheaper.
        let _ = with_bridge(|_, _| Ok(()));
    }

    fn with_env<R>(f: impl FnOnce(&mut JNIEnv) -> jni::errors::Result<R>) -> Option<R> {
        let app = APP.get()?;
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let result = f(&mut env);
        if let Err(err) = &result {
            log::warn!("jni call failed: {err:?}");
            let _ = env.exception_describe();
            env.exception_clear();
        }
        result.ok()
    }

    fn bridge_class<'local>(env: &mut JNIEnv<'local>) -> Option<JClass<'local>> {
        if let Some(global) = BRIDGE_CLASS.get() {
            return Some(unsafe {
                JClass::from_raw(global.as_obj().as_raw() as jni::sys::jclass)
            });
        }
        let app = APP.get()?;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jobject) };
        let activity_class = env.get_object_class(&activity).ok()?;
        let loader = env
            .call_method(
                &activity_class,
                "getClassLoader",
                "()Ljava/lang/ClassLoader;",
                &[],
            )
            .ok()?
            .l()
            .ok()?;
        let name = env.new_string(BRIDGE).ok()?;
        let loaded = env
            .call_method(
                &loader,
                "loadClass",
                "(Ljava/lang/String;)Ljava/lang/Class;",
                &[JValue::Object(&name)],
            )
            .ok()?
            .l()
            .ok()?;
        let global = env.new_global_ref(loaded).ok()?;
        let _ = BRIDGE_CLASS.set(global);
        BRIDGE_CLASS
            .get()
            .map(|g| unsafe { JClass::from_raw(g.as_obj().as_raw() as jni::sys::jclass) })
    }

    fn with_bridge<R>(
        f: impl FnOnce(&mut JNIEnv, JClass) -> jni::errors::Result<R>,
    ) -> Option<R> {
        with_env(|env| {
            let class = bridge_class(env).ok_or(jni::errors::Error::NullPtr("PlatformBridge"))?;
            f(env, class)
        })
    }

    fn call_static(method: &str, signature: &str, args: &[JValue]) -> Option<()> {
        with_bridge(|env, class| {
            env.call_static_method(class, method, signature, args)?;
            Ok(())
        })
    }

    /// Local UTC offset in milliseconds, from the JVM's default timezone.
    /// Cached: used for civil-date <-> instant conversion (reminders).
    pub fn utc_offset_ms() -> i64 {
        static CACHE: OnceLock<i64> = OnceLock::new();
        *CACHE.get_or_init(|| {
            with_env(|env| {
                let tz = env
                    .call_static_method(
                        "java/util/TimeZone",
                        "getDefault",
                        "()Ljava/util/TimeZone;",
                        &[],
                    )?
                    .l()?;
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as i64)
                    .unwrap_or(0);
                let offset = env
                    .call_method(&tz, "getOffset", "(J)I", &[JValue::Long(now)])?
                    .i()?;
                Ok(offset as i64)
            })
            .unwrap_or(0)
        })
    }

    pub fn files_dir() -> std::path::PathBuf {
        APP.get()
            .and_then(|app| app.internal_data_path())
            .unwrap_or_else(|| std::path::PathBuf::from("."))
    }

    /// Status-bar and navigation-bar heights in egui points.
    ///
    /// The window is edge-to-edge, so the UI has to leave room for both itself.
    fn system_dimen(env: &mut JNIEnv, resources: &JObject, name: &str) -> Option<f32> {
        let name = env.new_string(name).ok()?;
        let dimen = env.new_string("dimen").ok()?;
        let android = env.new_string("android").ok()?;
        let id = env
            .call_method(
                resources,
                "getIdentifier",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I",
                &[
                    JValue::Object(&name),
                    JValue::Object(&dimen),
                    JValue::Object(&android),
                ],
            )
            .ok()?
            .i()
            .ok()?;
        if id == 0 {
            return None;
        }
        let px = env
            .call_method(resources, "getDimensionPixelSize", "(I)I", &[JValue::Int(id)])
            .ok()?
            .i()
            .ok()?;
        Some(px as f32)
    }

    pub fn system_bar_insets() -> (f32, f32) {
        static CACHE: OnceLock<(f32, f32)> = OnceLock::new();
        *CACHE.get_or_init(|| {
            with_env(|env| {
                let app = APP
                    .get()
                    .ok_or(jni::errors::Error::NullPtr("android app"))?;
                let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jobject) };
                let resources = env
                    .call_method(&activity, "getResources", "()Landroid/content/res/Resources;", &[])?
                    .l()?;
                let metrics = env
                    .call_method(
                        &resources,
                        "getDisplayMetrics",
                        "()Landroid/util/DisplayMetrics;",
                        &[],
                    )?
                    .l()?;
                let density = env.get_field(&metrics, "density", "F")?.f()? as f32;
                let density = if density > 0.5 { density } else { 2.75 };
                let status = system_dimen(env, &resources, "status_bar_height").unwrap_or(0.0);
                let nav = system_dimen(env, &resources, "navigation_bar_height").unwrap_or(0.0);
                Ok((status / density, nav / density))
            })
            .unwrap_or((0.0, 0.0))
        })
    }

    pub fn system_dark() -> bool {
        with_env(|env| {
            let app = APP.get().ok_or(jni::errors::Error::NullPtr("app"))?;
            let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jobject) };
            let resources = env
                .call_method(&activity, "getResources", "()Landroid/content/res/Resources;", &[])?
                .l()?;
            let config = env
                .call_method(
                    &resources,
                    "getConfiguration",
                    "()Landroid/content/res/Configuration;",
                    &[],
                )?
                .l()?;
            let mode = env.get_field(&config, "uiMode", "I")?.i()?;
            Ok((mode & 0x30) == 0x20)
        })
        .unwrap_or(false)
    }

    pub fn refresh_widgets() {
        call_static("refreshWidgets", "()V", &[]);
    }

    /// Starts a background holiday refresh in Kotlin (forced or once a month).
    pub fn maybe_update_holidays(force: bool) {
        with_bridge(|env, class| {
            env.call_static_method(
                class,
                "maybeUpdateHolidays",
                "(Z)V",
                &[JValue::Bool(force as u8)],
            )?;
            Ok(())
        });
    }

    pub fn toast(message: &str) {
        with_bridge(|env, class| {
            let text = env.new_string(message)?;
            env.call_static_method(
                class,
                "toast",
                "(Ljava/lang/String;)V",
                &[JValue::Object(&text)],
            )?;
            Ok(())
        });
    }

    pub fn notify_now(title: &str, body: &str) {
        with_bridge(|env, class| {
            let t = env.new_string(title)?;
            let b = env.new_string(body)?;
            env.call_static_method(
                class,
                "notifyNow",
                "(JLjava/lang/String;Ljava/lang/String;)V",
                &[JValue::Long(0), JValue::Object(&t), JValue::Object(&b)],
            )?;
            Ok(())
        });
    }

    pub fn schedule_reminder(event_id: i64, trigger_at_ms: i64, title: &str, body: &str) {
        with_bridge(|env, class| {
            let t = env.new_string(title)?;
            let b = env.new_string(body)?;
            env.call_static_method(
                class,
                "scheduleReminder",
                "(JJLjava/lang/String;Ljava/lang/String;)Z",
                &[
                    JValue::Long(event_id),
                    JValue::Long(trigger_at_ms),
                    JValue::Object(&t),
                    JValue::Object(&b),
                ],
            )?;
            Ok(())
        });
    }

    pub fn cancel_reminders() {
        call_static("cancelAllReminders", "()V", &[]);
    }

    pub fn request_file_picker() {
        with_bridge(|env, class| {
            let mime = env.new_string("*/*")?;
            env.call_static_method(
                class,
                "requestFilePicker",
                "(Ljava/lang/String;I)Z",
                &[JValue::Object(&mime), JValue::Int(1001)],
            )?;
            Ok(())
        });
    }

    pub fn open_notification_settings() {
        call_static("openNotificationSettings", "()V", &[]);
    }

    pub fn open_exact_alarm_settings() {
        call_static("openExactAlarmSettings", "()V", &[]);
    }

    pub fn notifications_enabled() -> bool {
        with_bridge(|env, class| {
            env.call_static_method(class, "notificationsEnabled", "()Z", &[])?
                .z()
        })
        .unwrap_or(false)
    }

    pub fn exact_alarm_allowed() -> bool {
        with_bridge(|env, class| {
            env.call_static_method(class, "exactAlarmAllowed", "()Z", &[])?
                .z()
        })
        .unwrap_or(false)
    }

    /// The Kotlin side may call this after a pick; the UI reads the copied file
    /// from disk either way.
    #[no_mangle]
    pub extern "system" fn Java_com_macaron_calendar_NativeBack_onBack(
        _env: JNIEnv,
        _class: JObject,
    ) -> jni::sys::jboolean {
        if super::request_back() {
            jni::sys::JNI_TRUE
        } else {
            jni::sys::JNI_FALSE
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_macaron_calendar_NativeFilePick_onPicked(
        _env: JNIEnv,
        _class: JObject,
        _request_code: jni::sys::jint,
        _ok: jni::sys::jboolean,
        _name: JString,
    ) {
        log::info!("document picker finished");
    }
}

#[cfg(not(target_os = "android"))]
mod imp {
    pub fn files_dir() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join("rtcalendar-host");
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    pub fn utc_offset_ms() -> i64 {
        // The host has no JVM; UTC is fine for screenshots/tests.
        0
    }

    pub fn system_dark() -> bool {
        false
    }

    pub fn system_bar_insets() -> (f32, f32) {
        (0.0, 0.0)
    }
    pub fn refresh_widgets() {}
    pub fn maybe_update_holidays(_force: bool) {}
    pub fn toast(message: &str) {
        println!("[toast] {message}");
    }
    pub fn notify_now(title: &str, body: &str) {
        println!("[notify] {title}: {body}");
    }
    pub fn schedule_reminder(_event_id: i64, _trigger_at_ms: i64, _title: &str, _body: &str) {}
    pub fn cancel_reminders() {}
    pub fn request_file_picker() {}
    pub fn open_notification_settings() {}
    pub fn open_exact_alarm_settings() {}
    pub fn notifications_enabled() -> bool {
        true
    }
    pub fn exact_alarm_allowed() -> bool {
        true
    }
}

pub use imp::*;

#[cfg(target_os = "android")]
pub fn init(app: &android_activity::AndroidApp) {
    imp::init(app);
}
