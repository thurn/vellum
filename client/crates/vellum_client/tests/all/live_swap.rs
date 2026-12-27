//! A live update builds the new library's client while the old client still runs, activates it
//! with the old client's handoff, and closes the old client afterwards
//! (`vellum_desktop::swap::live`). Whatever only one client at a time can hold must still reach
//! the new client after the swap. Two of those are checked here: the settings, which the old
//! client's writer keeps locked until it closes, and the console endpoint, whose name is the
//! process id. Before the endpoint waited for retirement, the new client found it taken and ran
//! without one, and before the settings writer retried its lock, the new client could not save
//! settings until the app restarted.
//!
//! Both clients are built from this library in one process, as the desktop host builds them
//! from two copies of it, and the console's name is the process id, so the swap runs in a child
//! process whose endpoint no other test shares.

use std::ffi::CString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::channel;

use app_client::settings::WindowMode;
use vellum_client::console::socket::{socket_dir, socket_path};
use vellum_client::ffi::{
    VELLUM_STATUS_OK, VellumClient, vellum_client_activate, vellum_client_close,
    vellum_client_fullscreen, vellum_client_handoff, vellum_client_new, vellum_client_offscreen,
    vellum_client_prepare, vellum_client_retired,
};
use vellum_client::settings;

use crate::ffi_computer::{Clock, computer_config};
use crate::live::try_exchange;

/// The environment variable that names the child's data folder.
const DATA: &str = "VELLUM_TEST_LIVE_SWAP_DATA";

/// The Baseline graphics tier, as `vellum_client_prepare` numbers it.
const BASELINE: u32 = 1;

#[test]
fn after_a_live_swap_the_new_client_saves_settings_and_answers_the_console() {
    let data = tempfile::tempdir().expect("a temporary data folder");
    // The harness names a test by its module path without the crate's name.
    let module = module_path!().split_once("::").map_or("", |(_, path)| path);
    let name = format!("{module}::live_swap_in_a_child_process");
    let output = Command::new(std::env::current_exe().expect("the test binary"))
        .args([name.as_str(), "--exact", "--ignored", "--nocapture"])
        .env(DATA, data.path())
        .output()
        .expect("the child runs");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "the child failed.\nstdout:\n{stdout}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // A filter that matched no test would succeed too.
    assert!(
        stdout.contains("1 passed"),
        "the child ran its test: {stdout}"
    );
}

#[test]
#[ignore = "run in a child process by after_a_live_swap_the_new_client_saves_settings_and_answers_the_console"]
#[allow(unsafe_code)]
fn live_swap_in_a_child_process() {
    let data = PathBuf::from(std::env::var_os(DATA).expect("the parent names the data folder"));
    let path = CString::new(data.to_str().expect("a UTF-8 path")).expect("no NUL");
    let console = socket_path(&socket_dir(), std::process::id());
    let (sender, _woke) = channel();
    let mut config = computer_config(&sender, std::ptr::null());
    config.data_dir = path.as_ptr();
    vellum_client::ffi::disable_updater_for_test();
    // SAFETY: the config, its strings and the handoff bytes outlive the calls that read them,
    // each client is used on this thread only, and the wake sender outlives both clients.
    unsafe {
        let old = vellum_client_new(&raw const config);
        assert!(!old.is_null(), "the old client starts");
        assert_eq!(vellum_client_offscreen(old, 1280, 720), VELLUM_STATUS_OK);
        let mut clock = Clock { app: old, now: 0 };
        let reply = ask(&mut clock, &console);
        assert!(
            reply.starts_with("ok\n"),
            "the old client's console: {reply}"
        );

        // The host builds the replacement while the old client runs, then hands it the old
        // client's state, then closes the old client, then says it has retired.
        config.wake_generation += 1;
        let new = vellum_client_prepare(
            &raw const config,
            std::ptr::null(),
            1280,
            720,
            1.0,
            BASELINE,
        );
        assert!(!new.is_null(), "the replacement is prepared");
        let handoff = handoff(old);
        let length = u32::try_from(handoff.len()).expect("a small handoff");
        assert_eq!(
            vellum_client_activate(new, handoff.as_ptr(), length),
            VELLUM_STATUS_OK
        );
        assert_eq!(vellum_client_offscreen(new, 1280, 720), VELLUM_STATUS_OK);
        vellum_client_close(old);
        vellum_client_retired(new);

        let mut clock = Clock {
            app: new,
            now: clock.now,
        };
        let reply = ask(&mut clock, &console);
        assert!(
            reply.starts_with("ok\n"),
            "the new client's console: {reply}"
        );
        assert_eq!(vellum_client_fullscreen(new, true), VELLUM_STATUS_OK);
        clock.until("the new client saves the fullscreen setting", || {
            settings::load(&data)
                .settings
                .is_some_and(|saved| saved.window_mode == WindowMode::Fullscreen)
        });
        vellum_client_close(new);
    }
}

/// Asks the console at `console` for its status while `clock` draws frames, since the console
/// may wait for a frame to answer.
fn ask(clock: &mut Clock, console: &Path) -> String {
    let path = console.to_owned();
    let asking = std::thread::spawn(move || {
        // A replacement opens its endpoint on a worker after it hears that the old client
        // retired, so retry until it listens.
        loop {
            if let Ok(reply) = try_exchange(&path, "run status") {
                return reply;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    });
    clock.until("the console answers", || asking.is_finished());
    asking.join().expect("the console thread")
}

/// The old client's handoff, as the desktop host reads it before the swap.
#[allow(unsafe_code)]
fn handoff(app: *mut VellumClient) -> Vec<u8> {
    // SAFETY: the client is live on this thread, and the buffer holds `length` bytes.
    unsafe {
        let length = vellum_client_handoff(app, std::ptr::null_mut(), 0);
        assert!(length > 0, "the old client hands off its state");
        let mut bytes = vec![0_u8; length as usize];
        assert_eq!(
            vellum_client_handoff(app, bytes.as_mut_ptr().cast(), length),
            length
        );
        bytes
    }
}
