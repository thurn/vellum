//! A frozen surface call can return successfully after the watchdog has recorded a hang.
//! Scene checks cannot see this. Start a live client with a private crash spool, draw until the
//! frames that finish deferred pipeline setup have measured a tier, and check the spool.

use std::ffi::CString;
use std::path::Path;
use std::time::{Duration, Instant};

use app_client::settings::Settings;
use vellum_client::ffi::{
    VELLUM_MODE_COMPUTER, VELLUM_MODE_MOBILE, VELLUM_STATUS_OK, VellumConfig,
    offscreen_with_limits, vellum_client_close, vellum_client_frame, vellum_client_frames_shown,
    vellum_client_new, vellum_client_status,
};
use vellum_client::frame_log;
use vellum_render::Limits;
use vellum_telemetry::{Caps, Kind, Spool};

use super::replay_config;
use crate::close::isolated_with;

#[test]
fn computer_startup_does_not_report_a_freeze() {
    startup(
        "ffi::startup::computer_startup_does_not_report_a_freeze",
        VELLUM_MODE_COMPUTER,
        Limits::Default,
    );
}

#[test]
fn mobile_startup_does_not_report_a_freeze() {
    startup(
        "ffi::startup::mobile_startup_does_not_report_a_freeze",
        VELLUM_MODE_MOBILE,
        Limits::Default,
    );
}

#[test]
fn deferred_startup_does_not_report_a_freeze() {
    startup(
        "ffi::startup::deferred_startup_does_not_report_a_freeze",
        VELLUM_MODE_COMPUTER,
        Limits::Deferred,
    );
}

#[allow(unsafe_code)]
fn startup(test: &str, mode: u32, limits: Limits) {
    // The watchdog observes one process-wide call. Keep every report on this machine.
    if !isolated_with(
        test,
        &[
            ("VELLUM_POSTHOG_HOST", "http://127.0.0.1:9"),
            ("VELLUM_WORKER_BASE", "http://127.0.0.1:9"),
            ("VELLUM_SENTRY_DSN", "http://key@127.0.0.1:9/1"),
        ],
    ) {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    vellum_client::settings::save(
        dir.path(),
        Settings {
            muted: true,
            analytics_answered: true,
            collect_crash_reports: true,
            collect_gameplay_logs: true,
            ..Settings::default()
        },
        &vellum_client::settings::Unknown::new(),
    )
    .unwrap();
    let path = CString::new(dir.path().to_str().unwrap()).unwrap();
    let config = VellumConfig {
        mode,
        fixture: std::ptr::null(),
        ..replay_config(&path)
    };
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    let layer = objc2_quartz_core::CAMetalLayer::new();
    vellum_client::ffi::disable_updater_for_test();
    // SAFETY: the config, path and any native layer outlive the client, used on one thread.
    unsafe {
        let app = vellum_client_new(&raw const config);
        assert!(!app.is_null());
        match limits {
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            Limits::Default => {
                use vellum_client::ffi::{
                    VELLUM_WINDOW_APPKIT_VIEW, VellumInsets, vellum_client_surface,
                    vellum_client_surface_window,
                };
                let handle = std::ptr::from_ref::<objc2_quartz_core::CAMetalLayer>(&layer)
                    .cast_mut()
                    .cast();
                let insets = VellumInsets::default();
                let status = if mode == VELLUM_MODE_MOBILE {
                    vellum_client_surface(app, handle, 800, 600, 1.0, insets)
                } else {
                    vellum_client_surface_window(
                        app,
                        VELLUM_WINDOW_APPKIT_VIEW,
                        handle,
                        std::ptr::null_mut(),
                        800,
                        600,
                        1.0,
                        insets,
                    )
                };
                assert_eq!(status, VELLUM_STATUS_OK);
            }
            _ => offscreen_with_limits(app, 800, 600, limits).unwrap(),
        }
        let started = Instant::now();
        let mut now = 0;
        loop {
            vellum_client_frame(app, now);
            assert_eq!(vellum_client_status(app), VELLUM_STATUS_OK);
            if vellum_client_frames_shown(app) > 0 && measured(dir.path()) {
                break;
            }
            assert!(
                started.elapsed() < Duration::from_secs(120),
                "startup never drew a frame and chose a tier"
            );
            std::thread::sleep(Duration::from_millis(16));
            now += 16_666_667;
        }
        vellum_client_close(app);
    }
    assert_no_freeze(dir.path());
}

/// Linux Vulkan shows a Baseline frame before the worker finishes building pipelines.
/// The tier line proves that a subsequent frame ran the probe on the host thread.
fn measured(dir: &Path) -> bool {
    let tier = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "jsonl"))
        .filter_map(|path| frame_log::read(&path).ok())
        .find_map(|log| log.tier);
    let Some(tier) = tier else {
        return false;
    };
    assert!(
        tier.median_ms.is_some(),
        "Enhanced was never measured: {tier:?}"
    );
    true
}

/// Checks that startup telemetry reached the spool and, where the test attaches a real layer as
/// the installed app does, that the watchdog recorded no freeze.
fn assert_no_freeze(dir: &Path) {
    let spool = Spool::new(dir, Caps::default());
    let entries = spool.entries();
    for entry in entries.iter().filter(|entry| entry.kind == Kind::Envelope) {
        let item = spool.read(entry).unwrap();
        let event = item.body.split(|&byte| byte == b'\n').nth(2).unwrap();
        let event: serde_json::Value = serde_json::from_slice(event).unwrap();
        // The watchdog compares wall-clock time with its limit. Elsewhere the test draws offscreen,
        // where attaching compiles every pipeline in one call. On a loaded machine, or under Wine,
        // that alone can pass the limit without a freeze. The `tier::sample` unit tests check
        // without a clock that the startup probe is bounded.
        if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            assert_ne!(
                event["tags"]["hang"], "true",
                "startup froze in {} for {} seconds",
                event["tags"]["hang_call"], event["extra"]["hang_seconds"]
            );
        }
    }
    assert!(
        entries.iter().any(|entry| entry.kind == Kind::Analytics),
        "the live client left no startup telemetry in the test spool"
    );
}
