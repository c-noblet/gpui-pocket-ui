// Modified by the shared fork (c-noblet/gpui-mobile).

//! The gallery of `gpui-pocket-ui`: one screen per group of Components, on
//! Android and iOS.
//!
//! On Android the `android-activity` crate calls `android_main`. On iOS
//! `main.m` calls `gpui_ios_register_app` and then starts GPUI.
//!
//! ```text
//! cargo ndk -t arm64-v8a -P 31 -o android/gradle/app/src/main/jniLibs build
//! cargo build --target aarch64-apple-ios-sim
//! ```

// Link gpui-pocket so its symbols (jni helpers, platform, etc.) are available.
extern crate gpui_pocket;

pub mod common;
pub mod screens;

#[cfg(any(target_os = "ios", target_os = "android"))]
use gpui::{App, WindowOptions, prelude::*};

#[cfg(any(target_os = "ios", target_os = "android"))]
use gpui_pocket_ui::{icon::Assets, theme::Theme};

#[cfg(target_os = "android")]
use gpui::Application;

#[cfg(any(target_os = "ios", target_os = "android"))]
use screens::{Router, Screen};

// ═══════════════════════════════════════════════════════════════════════════
// Android entry point
// ═══════════════════════════════════════════════════════════════════════════

#[cfg(target_os = "android")]
use gpui_pocket::android::jni;

/// Called by the `android-activity` crate on a dedicated native thread.
/// Does NOT return until the app is ready to exit.
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    // Logger first — so everything after this is visible in logcat.
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("gpui-pocket-ui-gallery"),
    );

    // Panic hook — routes panics to logcat instead of silently aborting.
    jni::install_panic_hook();

    log::info!("android_main: entered");

    // Initialise the global AndroidApp + AndroidPlatform.
    let _platform = jni::init_platform(&app);
    log::info!("android_main: platform initialised");

    // Get a SharedPlatform (Rc-compatible wrapper around the global
    // Arc<AndroidPlatform>) so we can hand it to GPUI.
    let shared = match jni::shared_platform() {
        Some(s) => s,
        None => {
            log::error!("android_main: shared_platform() returned None — aborting");
            return;
        }
    };

    log::info!("android_main: creating GPUI Application");

    // `Application::with_platform(...).run(...)` calls `Platform::run` which,
    // on Android, **blocks** by driving the native event loop.  The user's
    // `|cx| { ... }` closure is deferred: it runs inside `run_event_loop`
    // once `MainEvent::InitWindow` has delivered a native surface and an
    // `AndroidWindow` exists.
    //
    // Because `Platform::run` blocks, the `Application` stays alive on this
    // stack frame for the entire duration of the event loop.  This means the
    // `Rc<RefCell<AppContext>>` (which GPUI callbacks hold via `Weak`) remains
    // valid — solving the lifetime mismatch that previously caused
    // `default_prevented=false` on touch events and potential crashes.
    Application::with_platform(shared.into_rc())
        .with_assets(Assets::new(()))
        .run(|cx: &mut App| {
            log::info!("Application::run callback — opening window with Router");
            open_main_window(cx);
        });

    // `Application::run` returns here only after the event loop exits
    // (i.e. the activity was destroyed or quit() was called).
    log::info!("android_main: Application.run returned — activity will finish");
}

// ═══════════════════════════════════════════════════════════════════════════
// iOS entry point
// ═══════════════════════════════════════════════════════════════════════════

/// Minimal logger that routes Rust `log` crate messages through NSLog.
#[cfg(target_os = "ios")]
struct NsLogLogger;

#[cfg(target_os = "ios")]
impl log::Log for NsLogLogger {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            let msg = format!(
                "[{}] {}: {}",
                record.level(),
                record.target(),
                record.args()
            );
            nslog(&msg);
        }
    }
    fn flush(&self) {}
}

/// Call NSLog from Rust via raw FFI.
#[cfg(target_os = "ios")]
fn nslog(msg: &str) {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    unsafe {
        extern "C" {
            fn NSLog(fmt: *mut AnyObject, ...);
        }
        let c_msg = std::ffi::CString::new(msg).unwrap_or_default();
        let ns_msg: *mut AnyObject = msg_send![class!(NSString), alloc];
        let ns_msg: *mut AnyObject = msg_send![ns_msg, initWithUTF8String: c_msg.as_ptr()];
        let c_fmt = std::ffi::CString::new("%@").unwrap_or_default();
        let ns_fmt: *mut AnyObject = msg_send![class!(NSString), alloc];
        let ns_fmt: *mut AnyObject = msg_send![ns_fmt, initWithUTF8String: c_fmt.as_ptr()];
        NSLog(ns_fmt, ns_msg);
    }
}

#[cfg(target_os = "ios")]
/// Called by `main.m` before GPUI starts: registers what opens the gallery.
#[unsafe(no_mangle)]
pub extern "C" fn gpui_ios_register_app() {
    // Set up Rust logging → NSLog so log::info! etc. appear in devicectl --console.
    let _ = log::set_logger(&NsLogLogger).map(|()| log::set_max_level(log::LevelFilter::Info));

    // Panic hook → NSLog so panics are visible.
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("GPUI PANIC: {info}");
        nslog(&msg);
    }));

    gpui_pocket::ios::ffi::set_app_callback_with_assets(
        Assets::new(()),
        Box::new(open_main_window),
    );
}

/// Convenience entry point for the binary target (`main.rs`).
#[cfg(target_os = "ios")]
pub fn ios_main() {
    gpui_ios_register_app();
    gpui_pocket::ios::ffi::run_app();
}

// ═══════════════════════════════════════════════════════════════════════════
// Shared window creation
// ═══════════════════════════════════════════════════════════════════════════

/// Open the gallery window. On both platforms it is fullscreen.
#[cfg(any(target_os = "ios", target_os = "android"))]
fn open_main_window(cx: &mut App) {
    gpui_pocket_ui::init(Theme::default(), cx);
    screens::bind_keys(cx);

    let screen = linked_screen();
    cx.open_window(WindowOptions::default(), move |window, cx| {
        cx.new(|cx| Router::new(screen, window, cx))
    })
    // Dropping a pending window task cancels the request.
    .detach_and_log_err(cx);
    cx.activate(true);
}

/// The page named by the link the app was opened with, else the index.
#[cfg(any(target_os = "ios", target_os = "android"))]
fn linked_screen() -> Screen {
    match gpui_pocket::packages::deeplink::get_initial_link() {
        Ok(link) => link
            .and_then(|link| Screen::from_link(&link))
            .unwrap_or_default(),
        Err(error) => {
            log::warn!("no initial link: {error}");
            Screen::default()
        }
    }
}
