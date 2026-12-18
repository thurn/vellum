//! Offline save replay helpers, transcript buffer, and pause error formatting for `ConsoleService`.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use vellum_console::Reply;
use vellum_session::{Game, PauseError, ReplayFile, SessionId};

const MAX_TRANSCRIPT_LINES: usize = 500;

pub(super) fn push_command(transcript: &Mutex<VecDeque<String>>, line: &str) {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return;
    }
    let mut guard = transcript.lock().unwrap_or_else(PoisonError::into_inner);
    if guard.len() >= MAX_TRANSCRIPT_LINES {
        guard.pop_front();
    }
    guard.push_back(format!("> {trimmed}"));
}

pub(super) fn push_reply(transcript: &Mutex<VecDeque<String>>, reply: &Reply) {
    let mut guard = transcript.lock().unwrap_or_else(PoisonError::into_inner);
    for reply_line in &reply.lines {
        if guard.len() >= MAX_TRANSCRIPT_LINES {
            guard.pop_front();
        }
        guard.push_back(reply_line.to_plain_text());
    }
}

pub(super) fn read_transcript(transcript: &Mutex<VecDeque<String>>) -> String {
    transcript
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .cloned()
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn pause_error_reply(err: PauseError) -> Reply {
    match err {
        PauseError::NoGame => Reply::err("no game in progress; run `resume` to load a saved game"),
        PauseError::TimedOut => Reply::err("game thread did not answer within 2s; try `abandon`"),
        PauseError::Ended => Reply::err("game ended before the command ran; try `resume`"),
    }
}

/// Loads `path` into a synchronous [`Game`] on the service thread and runs read-only `f`.
pub(super) fn read_offline_save<R>(
    path: &Path,
    f: impl FnOnce(&mut Game) -> R,
) -> Result<R, Reply> {
    let file = ReplayFile::load(path, &vellum_cards::CARDS)
        .map_err(|err| Reply::err(format!("could not load {}: {err}", path.display())))?;
    let (mut game, _view) = Game::from_replay_with_shortcuts(
        &vellum_cards::CARDS,
        &file,
        SessionId(0),
        crate::sync::BUDGET,
        vellum_cards::SHORTCUTS,
    )
    .map_err(|err| Reply::err(format!("could not replay {}: {err}", path.display())))?;
    Ok(f(&mut game))
}

/// Loads `path` into a synchronous [`Game`] on the service thread, runs `f`, and atomically
/// writes the replay back to `path`.
pub(super) fn run_on_offline_save<R>(
    path: &Path,
    f: impl FnOnce(&mut Game) -> R,
) -> Result<R, Reply> {
    let file = ReplayFile::load(path, &vellum_cards::CARDS)
        .map_err(|err| Reply::err(format!("could not load {}: {err}", path.display())))?;
    let (mut game, _view) = Game::from_replay_with_shortcuts(
        &vellum_cards::CARDS,
        &file,
        SessionId(0),
        crate::sync::BUDGET,
        vellum_cards::SHORTCUTS,
    )
    .map_err(|err| Reply::err(format!("could not replay {}: {err}", path.display())))?;
    let result = f(&mut game);
    let bytes = game
        .replay()
        .to_bytes()
        .map_err(|err| Reply::err(format!("could not encode replay: {err}")))?;
    write_atomic(path, &bytes)
        .map_err(|err| Reply::err(format!("could not write {}: {err}", path.display())))?;
    Ok(result)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}
