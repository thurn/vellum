//! Rewinding a saved game ([`Sessions::rewind`]): the game in progress, which is stopped,
//! rewound and resumed, or a save with no game in progress, which is only rewritten.

use std::path::{Path, PathBuf};

use serde_json::json;
use vellum_messages::Msg;

use super::Sessions;
use super::resume::{Unusable, contained, resolve_save_name};
use crate::game::Rewind;
use crate::protocol::SessionId;
use crate::replay::{ReplayFile, write_atomic};
use crate::session::Retired;
use crate::writer::split_generation;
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
                let path = resolve_save_name(dir, save)?;
                Some(split_generation(&path).map_or(path, |(base, _)| base))
            }
            None => None,
        };
        let (path, mut live) = {
            let mut current = self.lock();
            let playing = (current.game.as_ref())
                .and_then(|(_, game)| game.replay_path())
                .map(Path::to_owned);
            let path = (named.clone().or_else(|| playing.clone()))
                .ok_or_else(|| no_save("no game in progress saves to a file"))?;
            let live = (playing.as_ref() == Some(&path)).then(|| {
                current.retire();
                std::mem::take(&mut current.retired)
            });
            (path, live)
        };
        // Joined without the lock, which a game thread that panics takes to forget its game.
        // Each thread writes its game's newest replay before it ends.
        if let Some(retired) = &mut live {
            std::mem::take(retired).into_iter().for_each(Retired::join);
        }
        let file = ReplayFile::load(&path, self.cards)?;
        let rewound = file.rewound(rewind)?;
        let before = before_path(&path);
        std::fs::copy(&path, &before).map_err(SessionError::io(&before))?;
        write_atomic(&path, &rewound.to_bytes()?).map_err(SessionError::io(&path))?;
        journal::info(
            "session",
            "a saved game was rewound",
            json!({
                "replay": path,
                "before": before,
                "rewind": format!("{rewind:?}"),
                "log": [file.log.len(), rewound.log.len()],
            }),
        );
        let session = if live.is_some() {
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
