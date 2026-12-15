//! Exercises `--uninstall` through a packaged macOS `.app` bundle and verifies it removes the
//! bundle and all per-user `~/Library/.../com.playvellum` state, while refusing to run when
//! another Vellum instance holds the data lock.

#![cfg(target_os = "macos")]

mod support;

use std::fs::{self, File};
use std::path::Path;
use std::process::Command;

#[test]
fn cli_uninstall_removes_bundle_and_all_local_state() {
    let scratch = support::Scratch::new("cli-macos-uninstall");
    let root = scratch.path();
    let home = root.join("home");
    let bundle = root.join("Applications/Vellum.app");
    let macos_dir = bundle.join("Contents/MacOS");
    fs::create_dir_all(&macos_dir).unwrap();

    let built = Path::new(env!("CARGO_BIN_EXE_vellum_desktop"));
    let executable = macos_dir.join("Vellum");
    fs::copy(built, &executable).unwrap();

    // Populate all per-user directories and files under the fake HOME.
    let app_support = home.join("Library/Application Support/com.playvellum");
    let cache = home.join("Library/Caches/com.playvellum");
    let logs = home.join("Library/Logs/com.playvellum");
    let prefs = home.join("Library/Preferences/com.playvellum.plist");
    let saved_state = home.join("Library/Saved Application State/com.playvellum.savedState");

    fs::create_dir_all(app_support.join("update/versions/abc")).unwrap();
    fs::write(app_support.join("update/versions/abc/manifest.json"), "{}").unwrap();
    fs::create_dir_all(cache.join("art")).unwrap();
    fs::write(cache.join("art/scan.jpg"), "img").unwrap();
    fs::create_dir_all(&logs).unwrap();
    fs::write(logs.join("vellum.jsonl"), "{}\n").unwrap();
    fs::create_dir_all(prefs.parent().unwrap()).unwrap();
    fs::write(&prefs, "plist").unwrap();
    fs::create_dir_all(&saved_state).unwrap();
    fs::write(saved_state.join("data.data"), "state").unwrap();

    // While another instance holds the `.lock`, `--uninstall` must refuse and leave data intact.
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(app_support.join(".lock"))
        .unwrap();
    lock.try_lock().unwrap();

    let blocked = Command::new(&executable)
        .arg("--uninstall")
        .env("HOME", &home)
        .env("VELLUM_NO_DIALOG", "1")
        .output()
        .unwrap();
    assert!(
        !blocked.status.success(),
        "uninstall must fail while another Vellum instance is running"
    );
    assert!(
        String::from_utf8_lossy(&blocked.stderr).contains("Quit Vellum before uninstalling."),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&blocked.stderr)
    );
    assert!(bundle.exists());
    assert!(app_support.exists());
    drop(lock);

    // Once released, `--uninstall` hard-removes everything including the running `.app` bundle.
    let output = Command::new(&executable)
        .arg("--uninstall")
        .env("HOME", &home)
        .env("VELLUM_NO_DIALOG", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!bundle.exists(), "Vellum.app bundle must be removed");
    assert!(!app_support.exists(), "Application Support must be removed");
    assert!(!cache.exists(), "Caches must be removed");
    assert!(!logs.exists(), "Logs must be removed");
    assert!(!prefs.exists(), "Preferences plist must be removed");
    assert!(
        !saved_state.exists(),
        "Saved Application State must be removed"
    );
}
