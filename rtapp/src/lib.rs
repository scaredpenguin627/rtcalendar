//! Macaron Calendar — the whole UI is Rust/egui.
//!
//! On Android the library is loaded by `android.app.NativeActivity`; the
//! Kotlin side of the APK only carries the home-screen widgets, notification
//! receivers and the file-picker bridge (Android does not allow those in
//! native code).

pub mod app;
pub mod civil;
pub mod data;
pub mod importer;
pub mod platform;
pub mod theme;
pub mod ui;

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("rtapp"),
    );
    log::info!("android_main: starting");

    crate::platform::init(&app);

    let options = eframe::NativeOptions {
        android_app: Some(app),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    if let Err(err) = eframe::run_native(
        "软糖日历",
        options,
        Box::new(|cc| Ok(Box::new(crate::app::App::new(cc)))),
    ) {
        log::error!("eframe::run_native failed: {err}");
    }
    // The event loop only returns once the Activity is gone. `android_main` is
    // not re-entered for a recycled process on this device, so the process must
    // die; otherwise the next launch shows a splash over a dead window.
    log::info!("event loop finished; exiting process");
    std::process::exit(0);
}
