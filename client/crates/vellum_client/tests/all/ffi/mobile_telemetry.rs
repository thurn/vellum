//! The live mobile feed reports startup and frame timing through the installed library.

use std::ffi::CString;
use std::path::Path;
use std::sync::mpsc::channel;
use std::time::Duration;

use app_client::settings::Settings;
use objc2_quartz_core::CAMetalLayer;
use serde_json::{Value, json};
use vellum_client::ffi::{
    VELLUM_STATUS_OK, VELLUM_SUSPENDED, VellumConfig, VellumInsets, render_dimensions, send_input,
    shows, vellum_client_close, vellum_client_frame, vellum_client_frames_shown,
    vellum_client_lifecycle, vellum_client_new, vellum_client_surface,
};
use vellum_client::frame_log::Tiered;
use vellum_telemetry::{Caps, Kind, Spool};

use super::{replay_config, summarized_log, woken};
use crate::close::isolated_with;

/// A windowless Metal layer uses the same surface entry point and timestamp
/// queries as the iOS host. The probe verdict depends on the measured median.
#[test]
#[allow(unsafe_code)]
fn mobile_automatic_reports_the_probe_and_background_frame_timings() {
    if !isolated_with(
        "ffi::mobile_telemetry::mobile_automatic_reports_the_probe_and_background_frame_timings",
        &[("VELLUM_POSTHOG_HOST", "http://127.0.0.1:9")],
    ) {
        return;
    }
    let dir = tempfile::tempdir().expect("a fresh installation");
    vellum_client::settings::save(
        dir.path(),
        Settings {
            // This test attaches a native layer, so the offscreen audio guard does not run.
            muted: true,
            analytics_answered: true,
            collect_gameplay_logs: true,
            ..Settings::default()
        },
        &vellum_client::settings::Unknown::new(),
    )
    .expect("the player's consent is saved");

    let path = CString::new(dir.path().to_str().unwrap()).unwrap();
    let (sender, woke) = channel::<u64>();
    let config = VellumConfig {
        display_hz: 60.0,
        fixture: std::ptr::null(),
        wake: Some(woken),
        context: std::ptr::from_ref(&sender).cast_mut().cast(),
        ..replay_config(&path)
    };
    let layer = CAMetalLayer::new();
    let handle = std::ptr::from_ref::<CAMetalLayer>(&layer).cast_mut().cast();
    // SAFETY: the config, layer and wake sender outlive the app, used on this thread alone.
    let (output, raster) = unsafe {
        let app = vellum_client_new(&raw const config);
        assert!(!app.is_null());
        assert_eq!(
            vellum_client_surface(app, handle, 800, 600, 1.0, VellumInsets::default()),
            VELLUM_STATUS_OK
        );

        let mut now = 0;
        loop {
            woke.recv_timeout(Duration::from_secs(120))
                .expect("the session wakes the host");
            vellum_client_frame(app, now);
            if shows(app, "Single Player") {
                break;
            }
            now += 1_000_000_000;
        }

        // The host clock spans the summary's minimum of 30 seconds without
        // making the test wait in real time. Ask for a draw even if the menu is idle.
        for _ in 0..40 {
            now += 1_000_000_000;
            send_input(app, app_client::Input::Nudge);
            vellum_client_frame(app, now);
        }
        assert!(
            vellum_client_frames_shown(app) > 0,
            "Metal presented frames"
        );
        let dimensions = render_dimensions(app).expect("the surface has a render target");
        assert_eq!(
            vellum_client_lifecycle(app, VELLUM_SUSPENDED),
            VELLUM_STATUS_OK
        );
        vellum_client_close(app);
        dimensions
    };

    let log = summarized_log(dir.path()).expect("the live mobile app wrote a frame summary");
    let tier = log.tier.expect("the startup probe ran");
    assert_eq!(tier.setting, "automatic");
    assert_eq!(tier.probe_frames, Some(5));
    let median = tier.median_ms.expect("the mobile probe measured Enhanced");
    let slowest = tier
        .slowest_ms
        .expect("the probe recorded its slowest frame");
    assert!(slowest >= median);
    let probe: Value = serde_json::from_str(include_str!(
        "../../../../../../data/client/tier-probe.json"
    ))
    .expect("tier-probe.json is valid JSON");
    let share = probe["share"].as_f64().expect("tier-probe.json has share") as f32;
    let (expected, expected_raster) = if median < tier.interval_ms * f64::from(share) {
        ("enhanced", [680, 510])
    } else {
        ("baseline", output)
    };
    assert_eq!(tier.tier, expected);
    assert_eq!(output, [800, 600]);
    assert_eq!(raster, expected_raster);

    let summary = log.summary.unwrap();
    assert!(
        summary.frames > summary.skipped,
        "the log counted presented frames"
    );
    assert_frame_fields(&serde_json::to_value(summary).unwrap());

    assert_background_analytics(dir.path(), &tier);
}

fn assert_background_analytics(dir: &Path, tier: &Tiered) {
    let spool = Spool::new(dir, Caps::default());
    let events: Vec<Value> = spool
        .entries()
        .into_iter()
        .filter(|entry| entry.kind == Kind::Analytics)
        .flat_map(|entry| {
            let item = spool.read(&entry).expect("the analytics spool is readable");
            serde_json::from_slice::<Vec<Value>>(&item.body).expect("an analytics batch is JSON")
        })
        .collect();
    let properties = |name| {
        &events
            .iter()
            .find(|event| event["event"] == name)
            .unwrap_or_else(|| panic!("{name} reached the analytics spool"))["properties"]
    };
    let chosen = properties("tier_chosen");
    assert_eq!(chosen["setting"], "automatic");
    assert_eq!(chosen["tier"], tier.tier);
    assert_eq!(chosen["median_ms"], json!(tier.median_ms));
    assert_eq!(chosen["slowest_ms"], json!(tier.slowest_ms));

    let frames = properties("frames_summary");
    assert_eq!(frames["screen"], "menus");
    assert_eq!(frames["reason"], "backgrounded");
    assert!(frames["seconds"].as_f64().unwrap() >= 30.0);
    assert_frame_fields(frames);
}

fn assert_frame_fields(summary: &Value) {
    for field in ["client_ms", "waited_ms", "encoded_ms", "gpu_ms"] {
        let percentiles = summary[field]
            .as_array()
            .unwrap_or_else(|| panic!("missing {field}"));
        assert_eq!(percentiles.len(), 3, "{field} has p50, p95 and p99");
    }
    let passes = summary["gpu_passes_ms"]
        .as_object()
        .expect("Metal sampled passes");
    assert!(!passes.is_empty());
    for (pass, percentiles) in passes {
        assert_eq!(
            percentiles.as_array().map(Vec::len),
            Some(2),
            "{pass} has p50 and p95"
        );
    }
}
