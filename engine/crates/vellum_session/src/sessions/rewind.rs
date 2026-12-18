//! Rewinding a saved game ([`Sessions::rewind`]): the game in progress, which is stopped,
//! rewound and resumed, or a save with no game in progress, which is only rewritten.

use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use serde_json::json;
use vellum_messages::Msg;

use super::Sessions;
use super::resume::{Unusable, contained, resolve_save_name};
use crate::game::{Game, Rewind};
use crate::protocol::SessionId;
use crate::replay::{ReplayFile, write_atomic};
use crate::session::Retired;
use crate::writer::{GENERATIONS, clear_backup_generations, generation_path, split_generation};
use crate::{SessionError, journal};

/// What [`Sessions::rewind`] did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rewound {
    /// The rewound game, resumed, if the rewind was of the game in progress.
    pub session: Option<SessionId>,
    /// The save that now holds the rewound game (`<name>.json`).
    pub path: PathBuf,
    /// Where the save as it was before the rewind is kept (`<name>.before-<n>.json`).
    pub before: PathBuf,
}

impl Sessions {
    /// Rewinds a saved game as `rewind` says ([`ReplayFile::rewound`]): the save named `save`
    /// in the replay folder (`<name>` or `<name>.json`), or with none named, the game in
    /// progress. The save as it was is kept beside it as `<name>.before-<n>.json`, with the
    /// first `n` from 1 that no file has, and the rewound record is written in its place.
    ///
    /// A save the game in progress writes is rewound with that game: the game is stopped and
    /// its newest replay written first, and the rewound game is resumed in its place, saving
    /// to the same file. A save with no game in progress is only rewritten, for a later
    /// resume ([`Sessions::resume_save`]).
    ///
    /// # Errors
    ///
    /// When no save is named and no game in progress has one, the save cannot be read or
    /// written, its record has nothing to rewind to, or the rewound game does not replay.
    pub fn rewind(&self, save: Option<&str>, rewind: &Rewind) -> Result<Rewound, SessionError> {
        let named = match save {
            Some(save) => {
                let dir = self
                    .replays
                    .as_deref()
                    .ok_or_else(|| no_save("no replay folder"))?;
                let requested = resolve_save_name(dir, save)?;
                let (base, start_gen) =
                    split_generation(&requested).unwrap_or_else(|| (requested.clone(), 0));
                Some((requested, base, start_gen))
            }
            None => None,
        };
        let (path, requested, start_gen, is_live, live_replay) = {
            let current = self.lock();
            let playing = (current.game.as_ref())
                .and_then(|(_, game)| game.replay_path())
                .map(Path::to_owned);
            let (requested, path, start_gen) = if let Some((requested, base, start_gen)) = named {
                (requested, base, start_gen)
            } else {
                let playing = playing
                    .clone()
                    .ok_or_else(|| no_save("no game in progress saves to a file"))?;
                (playing.clone(), playing, 0)
            };
            let is_live = playing.as_ref() == Some(&path);
            let live_replay = if is_live {
                current
                    .replay
                    .as_ref()
                    .and_then(|r| r.lock().unwrap_or_else(PoisonError::into_inner).clone())
            } else {
                None
            };
            (path, requested, start_gen, is_live, live_replay)
        };

        // Validate the rewind and its replay before retiring a live game so invalid arguments
        // or an unreplayable rewind leave the running game intact.
        let validated_preview = if is_live {
            let preview_file = match live_replay {
                Some(file) if start_gen == 0 => file,
                _ => self.load_generation(&path, &requested, start_gen)?.2,
            };
            let preview = preview_file.rewound(rewind)?;
            self.verify_replay(&preview)?;
            Some(preview)
        } else {
            None
        };

        if is_live {
            let retired = {
                let mut current = self.lock();
                let still_live = (current.game.as_ref()).and_then(|(_, game)| game.replay_path())
                    == Some(path.as_path());
                if still_live {
                    current.retire();
                    std::mem::take(&mut current.retired)
                } else {
                    Vec::new()
                }
            };
            // Joined without the lock, which a game thread that panics takes to forget its game.
            // Each thread writes its game's newest replay before it ends.
            retired.into_iter().for_each(Retired::join);
        }

        let (source, original_bytes, file) = self.load_generation(&path, &requested, start_gen)?;
        let rewound = file.rewound(rewind)?;
        let rewound_bytes = rewound.to_bytes()?;
        if validated_preview.as_ref() != Some(&rewound) {
            self.verify_replay(&rewound)?;
        }

        let before = before_path(&path);
        write_atomic(&before, &original_bytes).map_err(SessionError::io(&before))?;
        write_atomic(&path, &rewound_bytes).map_err(SessionError::io(&path))?;
        clear_backup_generations(&path).map_err(SessionError::io(&path))?;
        journal::info(
            "session",
            "a saved game was rewound",
            json!({
                "replay": path,
                "source": source,
                "before": before,
                "rewind": format!("{rewind:?}"),
                "log": [file.log.len(), rewound.log.len()],
            }),
        );
        let session = if is_live {
            let resumed = contained(|| self.resume_file(&rewound, &path, Some(&path)));
            Some(resumed.map_err(|unusable| match unusable {
                Unusable::Skip(e) => e,
                Unusable::MoveAside(reason) | Unusable::Stuck(reason) => no_save(&reason),
            })?)
        } else {
            None
        };
        Ok(Rewound {
            session,
            path,
            before,
        })
    }

    /// Loads the newest readable generation of `base` starting from `start_gen` (`.json`,
    /// `.1.json`, `.2.json`), returning its path, raw bytes, and parsed record.
    fn load_generation(
        &self,
        base: &Path,
        requested: &Path,
        start_gen: usize,
    ) -> Result<(PathBuf, Vec<u8>, ReplayFile), SessionError> {
        let candidates: Vec<PathBuf> = (start_gen..GENERATIONS)
            .map(|generation| generation_path(base, generation))
            .filter(|candidate| candidate.is_file())
            .collect();
        if candidates.is_empty() {
            return Err(SessionError::io(requested)(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("no saved game at {}", requested.display()),
            )));
        }
        let mut last_reason = None;
        for candidate in &candidates {
            match contained(|| {
                let file = ReplayFile::load(candidate, self.cards)?;
                let bytes = std::fs::read(candidate).map_err(SessionError::io(candidate))?;
                Ok((file, bytes))
            }) {
                Ok((file, bytes)) => return Ok((candidate.clone(), bytes, file)),
                Err(Unusable::Skip(error)) => return Err(error),
                Err(Unusable::MoveAside(reason) | Unusable::Stuck(reason)) => {
                    journal::info(
                        "session",
                        format!("a saved game generation could not be read for rewind: {reason}"),
                        json!({ "replay": candidate, "reason": reason }),
                    );
                    last_reason = Some(reason);
                }
            }
        }
        Err(no_save(&last_reason.unwrap_or_else(|| {
            format!("no readable generation for {}", requested.display())
        })))
    }

    /// Replays `file` inside `catch_unwind` to verify it is playable before writing it to disk.
    fn verify_replay(&self, file: &ReplayFile) -> Result<(), SessionError> {
        contained(|| {
            Game::from_replay_with_shortcuts(
                self.cards,
                file,
                SessionId(0),
                self.budget,
                self.shortcuts,
            )
            .map(|_| ())
        })
        .map_err(|unusable| match unusable {
            Unusable::Skip(e) => e,
            Unusable::MoveAside(reason) | Unusable::Stuck(reason) => no_save(&reason),
        })
    }
}

/// `<name>.before-<n>.json` beside the save at `path` (`<name>.json`), with the first `n` from 1
/// that no file has.
fn before_path(path: &Path) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let mut n = 1;
    loop {
        let before = path.with_file_name(format!("{stem}.before-{n}.json"));
        if !before.exists() {
            return before;
        }
        n += 1;
    }
}

fn no_save(reason: &str) -> SessionError {
    SessionError::BadReplay {
        reason: Msg::error_cause(reason),
    }
}
