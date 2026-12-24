//! Recovery mode startup resolution and console banner formatting.
//!
//! When the client starts in recovery mode (from a Tier 2 library reload, a recovery marker on
//! disk, a launch-guard crash-loop detection, or `--recovery`), this module ensures
//! `recovery.json` is written before any recovery action and builds the banner lines and
//! suggested commands shown in the console on the first drawn frame.

use std::path::Path;
#[cfg(feature = "tools")]
use std::sync::atomic::{AtomicBool, Ordering};

use vellum_console::{Line, Span, TokenClass};
use vellum_messages::Msg;
use vellum_session::journal;
use vellum_update::{RELOAD_REASON_RECOVERY, RecoveryMarker, RecoveryReason, has_game_in_progress};

/// Whether a call that hangs restarts a `tools` build, as it always restarts an installed app.
/// `vellum_client_hang_next_frame` sets it for the smoke test of the restart.
///
/// The `tools` build is also the one the integration tests link. They run many live clients in
/// one process, where a restart would end every test because one frame was slow on a loaded
/// machine, and would start the test program again with arguments it does not know.
#[cfg(feature = "tools")]
static RESTART_ARMED: AtomicBool = AtomicBool::new(false);

/// Lets the next hung call restart this `tools` build.
#[cfg(feature = "tools")]
pub(crate) fn arm_restart() {
    RESTART_ARMED.store(true, Ordering::Release);
}

/// Called on the watchdog thread when a call has run past its restart limit. Returns whether
/// the watchdog ends the process, which only a `tools` build that no test armed refuses
/// (`RESTART_ARMED`). A phone reads the marker on its next launch. On desktop even a player
/// who declined crash collection needs a monitor to restart the host, so start one on demand
/// without a dump socket.
pub(crate) fn frame_hang(data: &Path, call: &str, relaunch: bool) -> bool {
    #[cfg(feature = "tools")]
    if !RESTART_ARMED.load(Ordering::Acquire) {
        journal::warn(
            "watchdog",
            "a call ran past the limit at which an installed app restarts",
            serde_json::json!({ "call": call }),
        );
        return false;
    }
    let marker = RecoveryMarker::new(RecoveryReason::FrameHang, call, env!("VELLUM_COMMIT"));
    let error = marker.write(data).err().map(|error| error.to_string());
    // The session journal flushes each record before returning.
    journal::error(
        "watchdog",
        "a call into the client library hung",
        serde_json::json!({ "call": call, "marker_error": error }),
    );
    #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
    if relaunch && let Err(error) = ask_monitor_to_relaunch() {
        journal::error(
            "watchdog",
            "the crash monitor could not start",
            serde_json::json!({ "error": error.to_string() }),
        );
    }
    #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
    let _ = relaunch;
    true
}

#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
pub(crate) fn ask_monitor_to_relaunch() -> std::io::Result<()> {
    let mut monitor = std::process::Command::new(std::env::current_exe()?);
    monitor
        .arg(vellum_telemetry::minidump::MONITOR_FLAG)
        .arg("relaunch")
        .arg(std::process::id().to_string());
    // The test host needs the original offscreen library and temporary data folder.
    #[cfg(feature = "tools")]
    if std::env::args_os().any(|arg| arg == "--offscreen") {
        monitor.args(std::env::args_os().skip(1));
    }
    monitor.spawn().map(|_| ())
}

/// Resolves whether this startup enters recovery mode, writing `recovery.json` when needed.
///
/// - When `requested` is `Some("recovery")` (Tier 2 library reload after `with_client` caught a
///   panic), writes a `client-failed` marker before returning it.
/// - When `requested` names a known [`RecoveryReason`], reuses an existing matching marker on
///   disk (preserving its `detail` and timestamp) or writes a fresh one.
/// - When `requested` is `None` and `allow_marker` is `true` (live startup, not a fixture replay),
///   checks for an existing `recovery.json` on disk.
#[must_use]
pub fn resolve_startup(
    data_dir: &Path,
    requested: Option<&str>,
    allow_marker: bool,
) -> Option<RecoveryMarker> {
    let disk = !data_dir.as_os_str().is_empty();
    let Some(raw) = requested.map(str::trim) else {
        return if allow_marker && disk {
            RecoveryMarker::read(data_dir)
        } else {
            None
        };
    };
    let reason = RecoveryReason::parse(raw).unwrap_or(RecoveryReason::Asked);
    // A watchdog relaunch also passes --recovery. Keep the original cause and call site.
    if disk
        && raw != RELOAD_REASON_RECOVERY
        && let Some(marker) = RecoveryMarker::read(data_dir)
        && (reason == RecoveryReason::Asked || marker.reason == reason)
    {
        return Some(marker);
    }
    let marker = RecoveryMarker::new(reason, default_detail(reason), env!("VELLUM_COMMIT"));
    if disk {
        let _ = marker.write(data_dir);
    }
    Some(marker)
}

fn default_detail(reason: RecoveryReason) -> &'static str {
    match reason {
        RecoveryReason::ClientFailed => "a call into the client library panicked",
        RecoveryReason::FrameHang => "the frame thread hung and was restarted",
        RecoveryReason::CrashLoop => {
            "the last launch ended uncleanly within one minute while a game was in progress"
        }
        RecoveryReason::RepeatedPanic => "the session panicked twice at the same decision",
        RecoveryReason::Asked => "started in recovery mode",
    }
}

/// Builds the console banner lines and the first suggested command (for ghost text) shown when
/// the client starts in recovery mode.
#[must_use]
pub fn banner(
    client: &app_client::Client,
    marker: &RecoveryMarker,
    data_dir: &Path,
    log_dir: Option<&Path>,
) -> (Vec<Line>, Option<String>) {
    let mut lines = Vec::new();
    let label = |msg| format!("{} ", client.words().format(&msg));
    let mut header = vec![
        Span::new(TokenClass::Error, label(Msg::screen_console_recovery())),
        Span::new(TokenClass::Keyword, marker.reason.as_str()),
    ];
    if !marker.detail.is_empty() {
        header.push(Span::plain(format!(" — {}", marker.detail)));
    }
    lines.push(Line::from_spans(header));

    if let Some(error) = last_journal_error(data_dir, log_dir) {
        lines.push(Line::from_spans(vec![
            Span::new(TokenClass::Keyword, label(Msg::screen_console_last_error())),
            Span::new(TokenClass::Error, error),
        ]));
    }

    let suggestions = suggested_commands(marker.reason, data_dir);
    let mut spans = vec![Span::new(
        TokenClass::Keyword,
        label(Msg::screen_console_suggestions()),
    )];
    for (idx, cmd) in suggestions.iter().enumerate() {
        if idx > 0 {
            spans.push(Span::plain(", "));
        }
        spans.push(Span::new(TokenClass::Verb, *cmd));
    }
    lines.push(Line::from_spans(spans));

    let ghost = suggestions.first().map(|s| (*s).to_owned());
    (lines, ghost)
}

/// Returns two or three suggested commands for recovery mode; the first becomes the console's
/// ghost text.
#[must_use]
pub fn suggested_commands(reason: RecoveryReason, data_dir: &Path) -> Vec<&'static str> {
    match reason {
        RecoveryReason::RepeatedPanic => {
            vec!["rewind decision 1 --reroll", "saves", "exit-recovery"]
        }
        _ if has_saved_replays(data_dir) => {
            vec!["resume", "saves", "exit-recovery"]
        }
        _ => vec!["status", "log 20", "exit-recovery"],
    }
}

fn has_saved_replays(data_dir: &Path) -> bool {
    if has_game_in_progress(data_dir) {
        return true;
    }
    let replays = data_dir.join("replays");
    std::fs::read_dir(replays).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|entry| entry.path().extension().is_some_and(|ext| ext == "json"))
    })
}

/// Returns the most recent `Error` record from the in-memory journal ring buffer, or from the
/// journal file on disk if the ring buffer has no errors yet (for example after a fresh launch).
fn last_journal_error(data_dir: &Path, log_dir: Option<&Path>) -> Option<String> {
    let recent = journal::recent_nowait(50);
    if let Some(record) = recent
        .into_iter()
        .rev()
        .find(|record| record.level == journal::Level::Error)
    {
        return Some(format!("[{}] {}", record.source, record.message));
    }
    let journal_path = journal::path()
        .or_else(|| log_dir.map(|dir| dir.join("vellum.jsonl")))
        .unwrap_or_else(|| data_dir.join("logs").join("vellum.jsonl"));
    let text = std::fs::read_to_string(journal_path).ok()?;
    for line in text.lines().rev().take(200) {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if value.get("level").and_then(|v| v.as_str()) == Some("error")
            && let Some(msg) = value.get("message").and_then(|v| v.as_str())
        {
            let source = value
                .get("source")
                .and_then(|v| v.as_str())
                .unwrap_or("app");
            return Some(format!("[{source}] {msg}"));
        }
    }
    None
}
