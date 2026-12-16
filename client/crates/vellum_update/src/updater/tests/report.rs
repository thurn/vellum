//! What a poll reports for the app's log.

use serde_json::Value;

use super::*;

/// The reports made by the poll of the test that holds [`RECORDING`]. A [`Report`] is a plain
/// function, and downloads report from threads of their own, so the reports go to a static.
static SEEN: Mutex<Vec<(Severity, String, Value)>> = Mutex::new(Vec::new());

/// Held by a test while it records, so that two tests never record at once.
static RECORDING: Mutex<()> = Mutex::new(());

fn record(severity: Severity, message: &str, data: Value) {
    SEEN.lock()
        .unwrap()
        .push((severity, message.to_owned(), data));
}

/// Starts recording: clears what an earlier test recorded and keeps other tests out until the
/// guard drops.
fn recording() -> MutexGuard<'static, ()> {
    let guard = RECORDING.lock().unwrap_or_else(PoisonError::into_inner);
    SEEN.lock().unwrap().clear();
    guard
}

fn take() -> Vec<(Severity, String, Value)> {
    std::mem::take(&mut *SEEN.lock().unwrap())
}

#[test]
fn a_download_reports_its_size_each_retry_and_its_end() {
    let _recording = recording();
    let dir = tempfile::tempdir().unwrap();
    let contents: Vec<u8> = (0..=255).cycle().take(1000).collect();
    let bytes = manifest(11, &[("libvellum.dylib", &contents)]);
    let stub = Stub::default();
    stub.manifest(&bytes)
        .file(&contents, ok(&contents[..400]))
        .file(
            &contents,
            Answer {
                status: 206,
                etag: None,
                body: contents[400..].to_vec(),
            },
        );
    let (mut poller, _) = poller(dir.path(), &stub);
    poller.config.report = record;
    assert_eq!(poller.poll(), Outcome::Built(SHA.to_owned()));
    let seen = take();
    let messages: Vec<(Severity, &str)> = seen
        .iter()
        .map(|(severity, message, _)| (*severity, message.as_str()))
        .collect();
    assert_eq!(
        messages,
        [
            (Severity::Info, "new version"),
            (Severity::Warn, "download retry"),
            (Severity::Info, "downloaded"),
        ]
    );
    assert_eq!(seen[0].2["sha"], SHA);
    assert_eq!(seen[0].2["files"], 1);
    assert_eq!(seen[0].2["bytes"], 1000);
    assert_eq!(seen[1].2["path"], "libvellum.dylib");
    assert_eq!(seen[1].2["delay_ms"], 5000);
    assert_eq!(seen[2].2["files"], 1);
    assert_eq!(seen[2].2["bytes"], 1000);
}

#[test]
fn a_version_already_in_the_store_downloads_nothing() {
    let _recording = recording();
    let dir = tempfile::tempdir().unwrap();
    let bytes = manifest(11, &[("libvellum.dylib", b"library")]);
    let stub = Stub::default();
    stub.manifest(&bytes).file(b"library", ok(b"library"));
    let (mut poller, _) = poller(dir.path(), &stub);
    assert_eq!(poller.poll(), Outcome::Built(SHA.to_owned()));
    fs::remove_dir_all(Layout::new(dir.path()).version(SHA)).unwrap();
    let stub = Stub::default();
    stub.manifest(&bytes);
    let (mut poller, _) = super::poller(dir.path(), &stub);
    poller.config.report = record;
    assert_eq!(poller.poll(), Outcome::Built(SHA.to_owned()));
    let seen = take();
    assert_eq!(seen[1].1, "downloaded");
    assert_eq!(seen[1].2["files"], 0);
    assert_eq!(seen[1].2["bytes"], 0);
}
