//! Macaron Calendar (`rtcore`) — the domain core.
//!
//! Everything about *time* lives here: the Chinese lunisolar calendar, the
//! almanac (黄历) and recurrence expansion. The Android shell only renders what
//! this crate returns; no date maths happens in Kotlin.
//!
//! All public entry points are JNI functions (`Java_..._NativeCalendar_...`),
//! each returning a JSON string so the boundary stays small and versionable.
//! The pure-Rust modules are public as well, which keeps them unit-testable and
//! lets the host test-suite drive exactly the same code as the device.

pub mod almanac;
pub mod api;
pub mod lunar;
pub mod repeat;
pub mod solar;

mod data;
mod jni_api;
