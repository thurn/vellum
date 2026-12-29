//! Taking up the newest unfinished saved game when the app launches
//! ([`Sessions::resume_latest`]), resuming a named save ([`Sessions::resume_save`]), and moving
//! aside the saved games or rolling generations that cannot be restored so that one bad file
//! never stops the app from starting a game.

use std::any::Any;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::json;
use vellum_engine::CardTable;
use vellum_messages::Msg;

use super::Sessions;
use super::matches::Records;
use crate::protocol::{OutcomeView, SessionId, Status};
use crate::replay::ReplayFile;
use crate::writer::{GENERATIONS, generation_path, split_generation};
use crate::{Game, SessionError, journal};

/// The folder inside the replay folder that saved games which cannot be restored are moved to.
pub const UNREADABLE: &str = "unreadable";

/// The file in the replay folder that records the save the last launch resumed
/// ([`LastResume`]). It has no `.json` extension, so neither a launch nor a check of the folder
/// takes it for a saved game.
const RESUMES: &str = ".resumes";

/// How many launches in a row may resume one saved game at the same point. The next launch
/// moves it aside: a game that every launch resumes and no launch moves on could trap the
/// player in it, as a concession that was never saved once did.
const RESUMES_WITHOUT_PROGRESS: u32 = 3;

/// What [`Sessions::resume_latest`] or [`Sessions::resume_save`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Resumed {
    /// The game resumed, or the one already in progress; none if there was nothing to resume,
    /// and none from [`Sessions::find_latest`], which resumes nothing.
    pub session: Option<SessionId>,
    /// Whether an unfinished game was found: the one resumed, the one in progress, or the one
    /// [`Sessions::find_latest`] would resume.
    pub unfinished: bool,
    /// How many saved game files could not be restored and were moved to the `unreadable` folder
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

/// Why one saved game file was not resumed.
pub(super) enum Unusable {
    /// It is left in place for a build that can read it: a newer build wrote it, or it could
    /// not be read from disk.
    Skip(SessionError),
    /// It can never be restored: it does not parse or migrate, or its replay diverges or
    /// panics. The reason is for the journal.
    MoveAside(String),
    /// Too many launches in a row resumed this save at the same point without progress, so all
    /// of its generations should move aside together.
    Stuck(String),
}

impl From<SessionError> for Unusable {
    fn from(error: SessionError) -> Unusable {
        match error {
            SessionError::NewerFormat { .. } | SessionError::Io { .. } => Unusable::Skip(error),
            e => Unusable::MoveAside(e.to_string()),
        }
    }
}

/// One saved game in the replay folder and its existing rolling generations, newest first.
struct SaveGroup {
    /// Primary save path (`<name>.json`), where resumed play continues to save.
    base: PathBuf,
    /// Existing generation files on disk, newest first (`.json`, `.1.json`, `.2.json`).
    generations: Vec<PathBuf>,
}

impl Sessions {
    /// Check the same match record as `resume_save`, including the interval
    /// between committing the next game and writing its first replay.
    pub fn resumable_match(&self, path: &Path) -> bool {
        let Some(dir) = path.parent() else {
            return false;
        };
        let mut records = Records::read(dir);
        let target = records.previous.get(path).map_or(path, PathBuf::as_path);
        records.active.remove(target).is_some_and(|record| {
            contained(|| record.resume(self, target, false)).is_ok_and(|result| result.unfinished)
        })
    }

    /// Resumes the newest unfinished game in the replay folder: what the app takes up on
    /// launch. With a game already in progress, it resumes nothing and returns that game's
    /// session.
    ///
    /// It tries the saved games newest first, and for each save tries its rolling generations
    /// newest first (`<name>.json`, `<name>.1.json`, `<name>.2.json`). A file that does not
    /// parse or migrate, or whose replay diverges or panics, is moved to the `unreadable` folder
    /// ([`UNREADABLE`]) under its own name, journaled and counted, and the next older generation
    /// (or older save) is tried. A file a newer build wrote, or one that cannot be read, is left
    /// in place and passed over. A replay runs inside `catch_unwind`, so a save that sets off an
    /// engine bug cannot kill the calling thread, which at launch is the session thread.
    ///
    /// The first game found over, or left by the human, ends the search; a save that says its
    /// game ended ([`ReplayFile::ended`]) is over without replaying. Starting a game concedes
    /// the one in progress, so a game older than an ended one is unfinished only if the app
    /// crashed, and looking for one would mean replaying every game ever played. Pending ledger
    /// records are reconciled before this search, including records for games older than the
    /// newest save.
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

    /// Resumes the named save in the replay folder (`<name>` or `<name>.json`), replacing any
    /// game in progress, and falling back through its rolling generations (`.json`, `.1.json`,
    /// `.2.json`) when a newer generation cannot parse or replay. Bad generations are moved to
    /// [`UNREADABLE`], and resumed play continues saving to the primary path (`<name>.json`).
    ///
    /// # Errors
    ///
    /// When no replay folder is configured, `save` is not a plain file name, no generation of
    /// `save` exists, a generation cannot be read or was written by a newer build, or every
    /// existing generation fails to parse or replay.
    pub fn resume_save(&self, save: &str) -> Result<Resumed, SessionError> {
        let dir = self
            .replays
            .as_deref()
            .ok_or_else(|| SessionError::BadReplay {
                reason: Msg::error_cause("no replay folder is configured"),
            })?;
        let requested = resolve_save_name(dir, save)?;
        let (base, start_gen) =
            split_generation(&requested).unwrap_or_else(|| (requested.clone(), 0));
        if let Some(ledger) = &self.ledger {
            ledger.recover(dir, |path, link| self.verify_completion(path, link));
        }
        let mut records = Records::read(dir);
        let target = records.previous.get(&base).unwrap_or(&base);
        if let Some(record) = records.active.remove(target) {
            return contained(|| record.resume(self, target, true)).map_err(|error| match error {
                Unusable::Skip(error) => error,
                Unusable::MoveAside(reason) | Unusable::Stuck(reason) => SessionError::BadReplay {
                    reason: Msg::error_cause(reason),
                },
            });
        }
        let candidates: Vec<PathBuf> = (start_gen..GENERATIONS)
            .map(|generation| generation_path(&base, generation))
            .filter(|path| path.is_file())
            .collect();
        if candidates.is_empty() {
            return Err(SessionError::io(&requested)(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("no saved game named {save}"),
            )));
        }

        let mut moved_aside = 0;
        let mut last_reason = None;
        for path in &candidates {
            match contained(|| {
                let file = ReplayFile::load(path, self.cards)?;
                Ok(file)
            })
            .and_then(|file| {
                if file.match_game.is_some() {
                    return Err(Unusable::Skip(Sessions::match_unavailable()));
                }
                contained(|| self.resume_file(&file, path, Some(&base)))
            }) {
                Ok(session) => {
                    return Ok(Resumed {
                        session: Some(session),
                        unfinished: true,
                        moved_aside,
                    });
                }
                Err(Unusable::Skip(error)) => {
                    journal::info(
                        "session",
                        format!("a saved game is passed over: {error}"),
                        json!({ "replay": path, "error": error }),
                    );
                    return Err(error);
                }
                Err(Unusable::MoveAside(reason) | Unusable::Stuck(reason)) => {
                    if move_aside(dir, path, &reason) {
                        moved_aside += 1;
                    }
                    last_reason = Some(reason);
                }
            }
        }

        Err(SessionError::BadReplay {
            reason: Msg::error_cause(
                last_reason.unwrap_or_else(|| format!("no readable generation for {save}")),
            ),
        })
    }

    /// The search of [`Sessions::resume_latest`], resuming the game it finds if `resume`.
    fn latest(&self, resume: bool) -> Resumed {
        let current = self.lock();
        if let Some(session) = current.session() {
            let finished = current
                .series
                .as_ref()
                .is_some_and(super::LiveMatch::finished);
            return Resumed {
                session: (!finished).then_some(session),
                unfinished: !finished,
                moved_aside: 0,
            };
        }
        drop(current);
        let mut resumed = Resumed::default();
        let Some(dir) = self.replays.as_deref() else {
            return resumed;
        };
        if let Some(ledger) = &self.ledger {
            ledger.recover(dir, |path, link| self.verify_completion(path, link));
        }
        let mut records = Records::read(dir);
        let mut groups = replay_candidates(dir);
        groups.retain(|group| {
            !records.previous.contains_key(&group.base) && !records.active.contains_key(&group.base)
        });
        groups.extend(records.active.keys().map(|base| SaveGroup {
            base: base.clone(),
            generations: Vec::new(),
        }));
        groups.sort_by_cached_key(|g| std::cmp::Reverse(timestamp_key(&g.base)));
        'saves: for group in groups {
            if let Some(record) = records.active.remove(&group.base) {
                match contained(|| record.resume(self, &group.base, resume)) {
                    Ok(mut result) => {
                        result.moved_aside = resumed.moved_aside;
                        return result;
                    }
                    Err(_) => break,
                }
            }
            for path in &group.generations {
                match self.try_resume(dir, path, &group.base, resume) {
                    Ok(Found::Unfinished(session)) => {
                        resumed.session = session;
                        resumed.unfinished = true;
                        break 'saves;
                    }
                    // The newest game that replays is over.
                    Ok(Found::Over) => break 'saves,
                    Err(Unusable::Skip(e)) => {
                        journal::info(
                            "session",
                            format!("a saved game is passed over: {e}"),
                            json!({ "replay": path, "error": e }),
                        );
                        break;
                    }
                    Err(Unusable::MoveAside(reason)) => {
                        if move_aside(dir, path, &reason) {
                            resumed.moved_aside += 1;
                        }
                    }
                    Err(Unusable::Stuck(reason)) => {
                        for gen_path in &group.generations {
                            if gen_path.exists() && move_aside(dir, gen_path, &reason) {
                                resumed.moved_aside += 1;
                            }
                        }
                        break;
                    }
                }
            }
        }
        resumed
    }

    /// Confirms a staged completion from the saved decisions. A replay that diverges may
    /// still resume from a checkpoint, but cannot establish whether this result was saved.
    fn verify_completion(
        &self,
        path: &Path,
        link: Option<&crate::replay::MatchGame>,
    ) -> Option<bool> {
        match contained(|| {
            let file = ReplayFile::load(path, self.cards)?;
            if file.match_game.as_ref() != link || (link.is_some() && !file.ended) {
                return Ok(false);
            }
            let (_, view) = Game::replay_exactly_with_shortcuts(
                self.cards,
                &file,
                SessionId(0),
                self.shortcuts,
            )?;
            Ok(matches!(view.status, Status::Over { outcome }
                if !matches!(outcome, OutcomeView::Stalled { .. })))
        }) {
            Ok(finished) => Some(finished),
            Err(error) => {
                let reason = match error {
                    Unusable::Skip(error) => error.to_string(),
                    Unusable::MoveAside(reason) | Unusable::Stuck(reason) => reason,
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

    /// Resumes the saved game at `path` if it is unfinished and `resume`, saving subsequent
    /// decisions to `save_base`.
    fn try_resume(
        &self,
        dir: &Path,
        path: &Path,
        save_base: &Path,
        resume: bool,
    ) -> Result<Found, Unusable> {
        let unfinished = contained(|| {
            // The oldest format migrations replay the game as part of loading it.
            let file = ReplayFile::load(path, self.cards)?;
            // A save that says its game ended is over, whatever its log now replays to: a
            // newer build that replays it differently rebuilds it from a turn's beginning,
            // before its end.
            if file.ended || file.match_game.is_some() {
                return Ok(None);
            }
            // Check whether it ended before starting a session that could rewrite it.
            let (game, view) = Game::from_replay_with_shortcuts(
                self.cards,
                &file,
                SessionId(0),
                self.budget,
                self.shortcuts,
            )?;
            // A game every human has left goes on without them in a game of more than two, but
            // it is over for them: resuming it would only show them the others playing, and
            // with each launch resuming it again they could never get back to the start screen.
            let left = game.every_human_left();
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
            return Err(Unusable::Stuck(format!(
                "{RESUMES_WITHOUT_PROGRESS} launches in a row resumed it at the same point"
            )));
        }
        contained(|| self.resume_file(&file, path, Some(save_base)))
            .map(|session| Found::Unfinished(Some(session)))
    }
}

/// Resolves a console save name (`<name>` or `<name>.json`) inside `dir`, rejecting path
/// traversal or directory separators.
pub(super) fn resolve_save_name(dir: &Path, save: &str) -> Result<PathBuf, SessionError> {
    if save.is_empty() {
        return Err(SessionError::BadReplay {
            reason: Msg::error_cause("save name is empty"),
        });
    }
    let mut components = Path::new(save).components();
    let Some(Component::Normal(_)) = components.next() else {
        return Err(SessionError::BadReplay {
            reason: Msg::error_cause(format!("invalid save name: {save}")),
        });
    };
    if components.next().is_some() {
        return Err(SessionError::BadReplay {
            reason: Msg::error_cause(format!("invalid save name: {save}")),
        });
    }
    let file_name = if Path::new(save).extension().is_some_and(|ext| ext == "json") {
        save.to_owned()
    } else {
        format!("{save}.json")
    };
    Ok(dir.join(file_name))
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
            .and_then(|bytes| crate::json::from_bytes(&bytes).ok())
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

/// The newest generation of the newest saved game in the replay folder `dir`: the file
/// [`Sessions::resume_latest`] tries first, which while a game is in progress is the save that
/// game writes.
pub fn newest_save(dir: &Path) -> Option<PathBuf> {
    replay_candidates(dir)
        .into_iter()
        .next()?
        .generations
        .into_iter()
        .next()
}

/// Checks that this build resumes the saved game at `path` as it was played, for an app about
/// to change to this build in the middle of that game. The save must load, and its replay must
/// reach the end of its record with every turn's board as recorded, with no rebuild from a
/// turn's beginning ([`Game::replay_exactly`]): a rebuild would make the player play part of
/// the turn again. Nothing is written, and a panic in the replay is an error.
///
/// # Errors
///
/// Why the save would not resume as it was played.
pub fn check_resume(cards: &'static CardTable, path: &Path) -> Result<(), String> {
    let replayed = catch_unwind(AssertUnwindSafe(|| {
        let file = ReplayFile::load(path, cards)?;
        Game::replay_exactly(cards, &file, SessionId(0)).map(|_| ())
    }));
    match replayed {
        Ok(Ok(())) => Ok(()),
        Ok(Err(error)) => Err(error.to_string()),
        Err(panic) => Err(format!(
            "its replay panicked: {}",
            panic_message(panic.as_ref())
        )),
    }
}

/// Runs `replay`, turning a panic in it into [`Unusable::MoveAside`].
pub(super) fn contained<T>(
    replay: impl FnOnce() -> Result<T, SessionError>,
) -> Result<T, Unusable> {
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

/// Parses the `(seconds, nanos)` start timestamp that prefixes a replay file's stem.
pub(super) fn timestamp_key(base: &Path) -> Option<(u64, u32)> {
    let (start, _) = base.file_stem()?.to_str()?.split_once('-')?;
    let (seconds, nanos) = start.split_once('.').unwrap_or((start, "0"));
    Some((seconds.parse::<u64>().ok()?, nanos.parse::<u32>().ok()?))
}

/// The replay save groups in `dir`, newest first by the start time that begins each name, with
/// each save's existing rolling generations ordered newest first (`.json`, `.1.json`, `.2.json`).
fn replay_candidates(dir: &Path) -> Vec<SaveGroup> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut groups: BTreeMap<(u64, u32, PathBuf), Vec<(usize, PathBuf)>> = BTreeMap::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some((base, generation)) = split_generation(&path) else {
            continue;
        };
        let Some((seconds, nanos)) = timestamp_key(&base) else {
            continue;
        };
        groups
            .entry((seconds, nanos, base))
            .or_default()
            .push((generation, path));
    }
    groups
        .into_iter()
        .rev()
        .map(|((_, _, base), mut generations)| {
            generations.sort_unstable_by_key(|(generation, _)| *generation);
            SaveGroup {
                base,
                generations: generations.into_iter().map(|(_, path)| path).collect(),
            }
        })
        .collect()
}
