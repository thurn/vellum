//! What a library warns through the `log` crate, in an app started as a host starts it: the
//! journal, and so a bug report's `journal.jsonl`, gets a record with a time and no key or
//! address.

use std::ffi::CString;
use std::time::Duration;

use app_client::{Client, Config, Input};
use kit_ui::input::{Input as Device, Insets, Rect, Size};
use vellum_client::bugs::Bugs;
use vellum_client::ffi::{vellum_client_close, vellum_client_new};
use vellum_client::fixture;
use vellum_render::Picture;

#[test]
#[allow(unsafe_code)]
fn a_library_warning_is_in_a_bug_reports_journal_with_no_key_or_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    fixture::write("verbs-zones", &dir.path().join("verbs-zones.json"))
        .expect("the recording writes");
    let path = CString::new(dir.path().to_str().expect("a UTF-8 path")).expect("no NUL");
    let config = super::replay_config(&path);
    // SAFETY: the config and path outlive the client, used on this thread.
    unsafe {
        let app = vellum_client_new(&raw const config);
        assert!(!app.is_null());
        vellum_client_close(app);
    }
    let key = "0123456789abcdef".repeat(4);
    log::warn!(target: "relay_test", "same endpoint id {key} at 203.0.113.9:443");

    let report = bug_report(&dir.path().join("reports"));
    let journal = std::fs::read_to_string(report.join("journal.jsonl")).expect("the journal");
    let record = journal
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|r| r["source"] == "library" && r["data"]["target"] == "relay_test")
        .unwrap_or_else(|| panic!("no library record in {journal}"));
    assert_eq!(record["message"], "same endpoint id <key> at <ip>:443");
    assert_eq!(record["level"], "warn", "{record}");
    assert!(
        record["time"].as_str().is_some_and(|t| t.ends_with('Z')),
        "{record}"
    );
}

/// Saves a bug report of a blank window into `reports` and returns its folder.
fn bug_report(reports: &std::path::Path) -> std::path::PathBuf {
    let mut bugs = Bugs::new(reports.to_owned());
    let (sender, receiver) = std::sync::mpsc::channel();
    bugs.attach(vellum_host::Inbox::new(sender, || true));
    let window = Size {
        width: 100.0,
        height: 50.0,
    };
    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.handle(Input::Device(Device::Surface {
        size: window,
        scale: 1.0,
        safe_area: Insets::default(),
    }));
    client.frame(0);
    bugs.freeze(None);
    assert!(bugs.capture_wanted(false));
    bugs.captured(Ok(Picture {
        pixels: vec![90; 100 * 50 * 4],
        width: 100,
        height: 50,
    }));
    bugs.after(&client);
    bugs.save(
        &app_client::command::Request::SaveBug {
            description: "The relay dropped.".to_owned(),
            ai: false,
            region: Rect {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 50.0,
            },
            window,
        },
        None,
        None,
    );
    let saved = receiver.recv_timeout(Duration::from_secs(120));
    assert!(matches!(saved, Ok(Input::BugSaved(Ok(())))), "{saved:?}");
    std::fs::read_dir(reports)
        .expect("saved reports")
        .map(|entry| entry.expect("report entry").path())
        .find(|path| path.join("report.md").is_file())
        .expect("saved report")
}
