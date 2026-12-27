//! A call into the library that runs past the watchdog's restart limit, in the shared test
//! process. An installed app restarts then. A test process must not: a frame that was slow only
//! because the machine was loaded would end every other test in it.

use std::ffi::CString;
use std::panic::Location;
use std::time::Duration;

use vellum_client::ffi::{
    VELLUM_MODE_COMPUTER, VELLUM_STATUS_OK, VellumConfig, vellum_client_close, vellum_client_new,
    vellum_client_status,
};
use vellum_telemetry::hang;

use super::replay_config;
use crate::close::isolated_with;

#[test]
#[allow(unsafe_code)]
fn a_call_past_the_restart_limit_does_not_end_the_test_process() {
    // The watchdog observes one process-wide call, which other tests' calls would replace. If
    // it ends the child process, `isolated_with` fails here.
    if !isolated_with(
        "ffi::slow_call::a_call_past_the_restart_limit_does_not_end_the_test_process",
        &[
            ("VELLUM_POSTHOG_HOST", "http://127.0.0.1:9"),
            ("VELLUM_WORKER_BASE", "http://127.0.0.1:9"),
            ("VELLUM_SENTRY_DSN", "http://key@127.0.0.1:9/1"),
        ],
    ) {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let path = CString::new(dir.path().to_str().unwrap()).unwrap();
    let config = VellumConfig {
        mode: VELLUM_MODE_COMPUTER,
        fixture: std::ptr::null(),
        ..replay_config(&path)
    };
    vellum_client::ffi::disable_updater_for_test();
    // SAFETY: the config and path outlive the client, used on this thread.
    unsafe {
        let app = vellum_client_new(&raw const config);
        assert!(!app.is_null());
        let journal = vellum_session::journal::path().expect("a live app has a journal");
        {
            // Marks a call as `vellum_client_frame` does, with a limit it passes at once in place
            // of 20 seconds, and holds it until the watchdog has acted on it.
            let _running = hang::enter_within(Location::caller(), Duration::from_millis(1));
            while !std::fs::read_to_string(&journal)
                .unwrap()
                .contains("a call ran past the limit at which an installed app restarts")
            {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        assert_eq!(vellum_client_status(app), VELLUM_STATUS_OK);
        vellum_client_close(app);
    }
}
