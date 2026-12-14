//! Taking up the newest unfinished saved game when the app launches
//! ([`Sessions::resume_latest`]), and moving aside the saved games that cannot be restored so
//! that one bad file never stops the app from starting a game.

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::Sessions;
use crate::protocol::{OutcomeView, SessionId, Status};
use crate::replay::ReplayFile;
use crate::{Game, SessionError, journal};

/// The folder inside the replay folder that saved games which cannot be restored are moved to.
pub const UNREADABLE: &str = "unreadable";

/// The file in the replay folder that records the save the last launch resumed
/// ([`LastResume`]). It has no `.json` extension, so neither a launch nor a check of the folder takes it for a saved game.
const RESUMES: &str = ".resumes";

/// How many launches in a row may resume one saved game at the same point. The next launch
/// moves it aside: a game that every launch resumes and no launch moves on could trap the
/// player in it, as a concession that was never saved once did.
const RESUMES_WITHOUT_PROGRESS: u32 = 3;

/// What [`Sessions::resume_latest`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Resumed {
    /// The game resumed, or the one already in progress; none if there was nothing to resume,
    /// and none from [`Sessions::find_latest`], which resumes nothing.
    pub session: Option<SessionId>,
    /// Whether an unfinished game was found: the one resumed, the one in progress, or the one
    /// [`Sessions::find_latest`] would resume.
    pub unfinished: bool,
    /// How many saved games could not be restored and were moved to the `unreadable` folder
    /// inside the replay folder on the way.
    pub moved_aside: u32,
}

/// What one saved game that replays is.
enum Found {
    /// Its game is over, or the human has left it.
    Over,
    /// Its game is unfinished, and resumed in this session if one is given.
    Unfinished(Option<SessionId>),
}

/// Why one saved game was not resumed.
enum Unusable {
    /// It is left in place for a build that can read it: a newer build wrote it, or it could
    /// not be read from disk.
    Skip(SessionError),
    /// It can never be restored: it does not parse or migrate, or its replay diverges or
    /// panics. The reason is for the journal.
    MoveAside(String),
}

impl From<SessionError> for Unusable {
    fn from(error: SessionError) -> Unusable {
        match error {
            SessionError::NewerFormat { .. } | SessionError::Io { .. } => Unusable::Skip(error),
            e => Unusable::MoveAside(e.to_string()),
        }
    }
}

impl Sessions {
    /// Resumes the newest unfinished game in the replay folder: what the app takes up on
    /// launch. With a game already in progress, it resumes nothing and returns that game's
    /// session.
    ///
    /// It tries the saved games newest first. A file that does not parse or migrate, or whose
    /// replay diverges or panics, is moved to the `unreadable` folder ([`UNREADABLE`]) under
    /// its own name, journaled and counted, and the next older one is tried. A file a newer
    /// build wrote, or one that cannot be read, is left in place and passed over. A replay runs
    /// inside `catch_unwind`, so a save that sets off an engine bug cannot kill the calling
    /// thread, which at launch is the session thread.
    ///
    /// The first game found over, or left by the human, ends the search. Starting a game concedes the one in progress,
    /// so a game older than an ended one is unfinished only if the app crashed, and looking for
    /// one would mean replaying every game ever played. Pending ledger records are reconciled
    /// before this search, including records for games older than the newest save.
    pub fn resume_latest(&self) -> Resumed {
        self.latest(true)
    }

    /// Looks for the game [`Sessions::resume_latest`] would resume, replaying it to see that it
    /// is unfinished but starting no session, so that the start screen can offer Continue. It
    /// moves aside the saved games that cannot be restored, as `resume_latest` does, but does
    /// not count toward the launches that resume a save at the same point.
    pub fn find_latest(&self) -> Resumed {
        self.latest(false)
    }

    /// The search of [`Sessions::resume_latest`], resuming the game it finds if `resume`.
    fn latest(&self, resume: bool) -> Resumed {
        if let Some((session, _)) = &self.lock().game {
            return Resumed {
                session: Some(*session),
                unfinished: true,
                moved_aside: 0,
            };
        }
        let mut resumed = Resumed::default();
        let Some(dir) = self.replays.as_deref() else {
            return resumed;
        };
        if let Some(ledger) = &self.ledger {
            ledger.recover(dir, |path| self.verify_completion(path));
        }
        for path in replay_candidates(dir) {
            match self.try_resume(dir, &path, resume) {
                Ok(Found::Unfinished(session)) => {
                    resumed.session = session;
                    resumed.unfinished = true;
                    break;
                }
                // The newest game that replays is over.
                Ok(Found::Over) => break,
                Err(Unusable::Skip(e)) => journal::info(
                    "session",
                    format!("a saved game is passed over: {e}"),
                    json!({ "replay": path, "error": e }),
                ),
                Err(Unusable::MoveAside(reason)) => {
                    if move_aside(dir, &path, &reason) {
                        resumed.moved_aside += 1;
                    }
                }
            }
        }
        resumed
    }

    /// Confirms a staged completion from the saved decisions. A replay that diverges may
    /// still resume from a checkpoint, but cannot establish whether this result was saved.
    fn verify_completion(&self, path: &Path) -> Option<bool> {
        match contained(|| {
            let file = ReplayFile::load(path, self.cards)?;
            let (_, view) =
                Game::replay_exactly_with_combos(self.cards, &file, SessionId(0), self.combos)?;
            Ok(matches!(view.status, Status::Over { outcome }
                if !matches!(outcome, OutcomeView::Stalled { .. })))
        }) {
            Ok(finished) => Some(finished),
            Err(error) => {
                let reason = match error {
                    Unusable::Skip(error) => error.to_string(),
                    Unusable::MoveAside(reason) => reason,
                };
                journal::info(
                    "ledger",
                    format!("a game completion could not be verified: {reason}"),
                    json!({ "replay": path }),
                );
                None
            }
        }
    }

    /// Resumes the saved game at `path` if it is unfinished and `resume`.
    fn try_resume(&self, dir: &Path, path: &Path, resume: bool) -> Result<Found, Unusable> {
        let unfinished = contained(|| {
            // The oldest format migrations replay the game as part of loading it.
            let file = ReplayFile::load(path, self.cards)?;
            // Check whether it ended before starting a session that could rewrite it.
            let (_, view) = Game::from_replay_with_combos(
                self.cards,
                &file,
                SessionId(0),
                self.budget,
                self.combos,
            )?;
            // A game the human has left goes on without them in a game of more than two, but
            // it is over for them: resuming it would only show them the others playing, and
            // with each launch resuming it again they could never get back to the start screen.
            let left = file.human.is_some() && view.players.you().left.is_some();
            let over = matches!(view.status, Status::Over { .. }) || left;
            Ok((!over).then_some(file))
        })?;
        let Some(file) = unfinished else {
            return Ok(Found::Over);
        };
        if !resume {
            return Ok(Found::Unfinished(None));
        }
        let launches = LastResume::note(dir, path, file.log.len());
        if launches > RESUMES_WITHOUT_PROGRESS {
            return Err(Unusable::MoveAside(format!(
                "{RESUMES_WITHOUT_PROGRESS} launches in a row resumed it at the same point"
            )));
        }
        contained(|| self.resume_file(&file, path, Some(path)))
            .map(|session| Found::Unfinished(Some(session)))
    }
}

/// The save the last launch resumed, how far its game had gone, and how many launches in a row
/// resumed it there ([`RESUMES`]).
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct LastResume {
    /// The save's file name.
    replay: String,
    /// How many entries its choice log held.
    log: usize,
    /// How many launches in a row resumed it with that many.
    launches: u32,
}

impl LastResume {
    /// Records that this launch resumes the save at `path` with `log` entries in its choice
    /// log, and returns how many launches in a row, this one included, resumed it with that
    /// many. A record that cannot be read counts from one, and one that cannot be written is
    /// journaled: the guard never keeps a game from resuming.
    fn note(dir: &Path, path: &Path, log: usize) -> u32 {
        let record = dir.join(RESUMES);
        let replay = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let last: LastResume = std::fs::read(&record)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let launches = if last.replay == replay && last.log == log {
            last.launches.saturating_add(1)
        } else {
            1
        };
        let now = LastResume {
            replay,
            log,
            launches,
        };
        let written = serde_json::to_vec(&now)
            .map_err(std::io::Error::other)
            .and_then(|bytes| crate::replay::write_atomic(&record, &bytes));
        if let Err(e) = written {
            journal::warn(
                "session",
                format!("the record of resumed games was not written: {e}"),
                json!({ "record": record }),
            );
        }
        launches
    }
}

/// Runs `replay`, turning a panic in it into [`Unusable::MoveAside`].
fn contained<T>(replay: impl FnOnce() -> Result<T, SessionError>) -> Result<T, Unusable> {
    match catch_unwind(AssertUnwindSafe(replay)) {
        Ok(result) => result.map_err(Unusable::from),
        Err(panic) => Err(Unusable::MoveAside(format!(
            "its replay panicked: {}",
            panic_message(panic.as_ref())
        ))),
    }
}

fn panic_message(panic: &(dyn Any + Send)) -> &str {
    if let Some(message) = panic.downcast_ref::<&str>() {
        message
    } else if let Some(message) = panic.downcast_ref::<String>() {
        message
    } else {
        "no message"
    }
}

/// Moves the saved game at `path` into the `unreadable` folder of `dir` under its own name,
/// with `.1`, `.2` and so on added if that name is taken, and journals where it went and
/// `why`. Returns whether it moved: if it cannot, that is journaled and the file stays.
fn move_aside(dir: &Path, path: &Path, why: &str) -> bool {
    let aside = dir.join(UNREADABLE);
    let moved = std::fs::create_dir_all(&aside).and_then(|()| {
        let to = free_name(&aside, path);
        std::fs::rename(path, &to).map(|()| to)
    });
    match moved {
        Ok(to) => {
            journal::warn(
                "session",
                format!("a saved game cannot be restored and was moved aside: {why}"),
                json!({ "replay": path, "movedTo": to, "reason": why }),
            );
            true
        }
        Err(e) => {
            journal::warn(
                "session",
                format!("a saved game cannot be restored, nor moved aside: {why}"),
                json!({ "replay": path, "reason": why, "error": e.to_string() }),
            );
            false
        }
    }
}

/// A name in `aside` for the file at `path` that no file has: its own, or with `.1`, `.2` and
/// so on added.
fn free_name(aside: &Path, path: &Path) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_os_string();
    let mut to = aside.join(&name);
    let mut n = 0;
    while to.exists() {
        n += 1;
        let mut numbered = name.clone();
        numbered.push(format!(".{n}"));
        to = aside.join(numbered);
    }
    to
}

/// The replay files in `dir`, newest first by the start time that begins each name.
fn replay_candidates(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<(u64, u32, PathBuf)> = entries
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.extension()? != "json" || !path.is_file() {
                return None;
            }
            let (start, _) = path.file_stem()?.to_str()?.split_once('-')?;
            let (seconds, nanos) = start.split_once('.').unwrap_or((start, "0"));
            Some((
                seconds.parse::<u64>().ok()?,
                nanos.parse::<u32>().ok()?,
                path,
            ))
        })
        .collect();
    files.sort_unstable_by(|a, b| b.cmp(a));
    files.into_iter().map(|(_, _, path)| path).collect()
}
