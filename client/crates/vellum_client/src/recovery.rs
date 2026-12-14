//! Recovery mode startup resolution and console banner formatting.
//!
//! When the client starts in recovery mode (from a Tier 2 library reload, a recovery marker on
//! disk, a launch-guard crash-loop detection, or `--recovery`), this module ensures
//! `recovery.json` is written before any recovery action and builds the banner lines and
//! suggested commands shown in the console on the first drawn frame.

use std::path::Path;

use vellum_console::{Line, Span, TokenClass};
use vellum_session::journal;
use vellum_update::{RELOAD_REASON_RECOVERY, RecoveryMarker, RecoveryReason, has_game_in_progress};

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
    let version = env!("VELLUM_COMMIT");
    if let Some(raw) = requested {
        let trimmed = raw.trim();
        let existing = RecoveryMarker::read(data_dir);
        let marker = if trimmed == RELOAD_REASON_RECOVERY {
            let marker = RecoveryMarker::new(
                RecoveryReason::ClientFailed,
                "a call into the client library panicked",
                version,
            );
            if !data_dir.as_os_str().is_empty() {
                let _ = marker.write(data_dir);
            }
            marker
        } else if let Some(reason) = RecoveryReason::parse(trimmed) {
            if let Some(existing) = existing
                && existing.reason == reason
            {
                existing
            } else {
                let detail = default_detail(reason);
                let marker = RecoveryMarker::new(reason, detail, version);
                if !data_dir.as_os_str().is_empty() {
                    let _ = marker.write(data_dir);
                }
                marker
            }
        } else if let Some(existing) = existing {
            existing
        } else {
            let marker = RecoveryMarker::new(RecoveryReason::Asked, trimmed, version);
            if !data_dir.as_os_str().is_empty() {
                let _ = marker.write(data_dir);
            }
            marker
        };
        return Some(marker);
    }
    if allow_marker && !data_dir.as_os_str().is_empty() {
        return RecoveryMarker::read(data_dir);
    }
    None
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
    marker: &RecoveryMarker,
    data_dir: &Path,
    log_dir: Option<&Path>,
) -> (Vec<Line>, Option<String>) {
    let mut lines = Vec::new();
    let header = if marker.detail.is_empty() {
        vec![
            Span::new(TokenClass::Error, "Recovery mode: "),
            Span::new(TokenClass::Keyword, marker.reason.as_str()),
        ]
    } else {
        vec![
            Span::new(TokenClass::Error, "Recovery mode: "),
            Span::new(TokenClass::Keyword, marker.reason.as_str()),
            Span::plain(format!(" — {}", marker.detail)),
        ]
    };
    lines.push(Line::from_spans(header));

    if let Some(error) = last_journal_error(data_dir, log_dir) {
        lines.push(Line::from_spans(vec![
            Span::new(TokenClass::Keyword, "Last journal error: "),
            Span::new(TokenClass::Error, error),
        ]));
    }

    let suggestions = suggested_commands(marker.reason, data_dir);
    let mut spans = vec![Span::new(TokenClass::Keyword, "Suggested commands: ")];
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
