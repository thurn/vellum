//! The opening replay names a stable match file. A pending settlement becomes
//! authoritative only when the writer installs that game's final replay.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use vellum_engine::Outcome;
use vellum_protocol::match_play::{CardCounts, DeckSplit, MatchId, MatchPhase};

use super::{Feeds, LiveMatch, MatchLaunch, OutcomeView};
use crate::match_play::{GameResult, MatchSideboards, OwnershipTransfer, SettledPools};
use crate::replay::{MatchGame, ReplayFile, write_atomic};
use crate::sessions::Resumed;
use crate::writer::{GENERATIONS, generation_path};
use crate::{Game, MatchState, Seat, SessionError, SessionId, Sessions, Status};

#[derive(Serialize, Deserialize)]
pub(in crate::sessions) struct Record {
    files: Vec<String>,
    abandoned: bool,
    opening: ReplayFile,
    last: [Option<OutcomeView>; 2],
    state: Snapshot,
    pending: Option<Snapshot>,
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
    id: MatchId,
    game: SessionId,
    game_number: u32,
    phase: MatchPhase,
    wins: [u8; 2],
    results: Vec<ResultEntry>,
    drafts: Option<[DeckSplit; 2]>,
    committed: [DeckSplit; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    remaining_ms: Option<u64>,
    submitted: [Option<DeckSplit>; 2],
}

#[derive(Serialize, Deserialize)]
struct ResultEntry {
    game: SessionId,
    seed: u64,
    chooser: u8,
    winner: Option<u8>,
    transfers: Vec<OwnershipTransfer>,
    basic_additions: [CardCounts; 2],
}

impl From<&MatchState> for Snapshot {
    fn from(state: &MatchState) -> Self {
        Self {
            id: state.id,
            game: state.game,
            game_number: state.game_number,
            phase: state.phase,
            wins: state.wins,
            results: state
                .results
                .iter()
                .map(|result| ResultEntry {
                    game: result.game,
                    seed: result.seed,
                    chooser: result.chooser.get(),
                    winner: match result.outcome {
                        Outcome::Win(seat) => Some(seat.get()),
                        Outcome::Draw => None,
                        Outcome::Stalled(_) => unreachable!("a stall cannot score"),
                    },
                    transfers: result.transfers.clone(),
                    basic_additions: result.basic_additions.clone(),
                })
                .collect(),
            drafts: state.settled.as_ref().map(|s| s.drafts.clone()),
            committed: state.committed.clone(),
            remaining_ms: state.remaining_ms,
            submitted: state.submitted.clone(),
        }
    }
}

fn seat(index: u8) -> Result<Seat, SessionError> {
    Seat::try_new(index)
        .filter(|s| s.index() < 2)
        .ok_or_else(Sessions::match_unavailable)
}

impl Snapshot {
    fn restore(
        self,
        sessions: &Sessions,
        registration: &ReplayFile,
    ) -> Result<MatchState, SessionError> {
        let opening = registration.start()?;
        let results = self
            .results
            .into_iter()
            .map(|r| {
                Ok(GameResult {
                    game: r.game,
                    seed: r.seed,
                    chooser: seat(r.chooser)?,
                    outcome: r
                        .winner
                        .map(seat)
                        .transpose()?
                        .map_or(Outcome::Draw, Outcome::Win),
                    transfers: r.transfers,
                    basic_additions: r.basic_additions,
                })
            })
            .collect::<Result<Vec<_>, SessionError>>()?;
        let mut settled = None;
        if let Some(drafts) = self.drafts {
            let result = results.last().ok_or_else(Sessions::match_unavailable)?;
            let sideboards = if self.phase == MatchPhase::Sideboarding {
                let pools = MatchSideboards::new(sessions.cards, &opening, &drafts)
                    .map_err(|_| Sessions::match_unavailable())?;
                if result.game != self.game {
                    return Err(Sessions::match_unavailable());
                }
                pools.check_locks(&self.submitted, &result.basic_additions)?;
                Some(pools)
            } else {
                None
            };
            settled = Some(SettledPools {
                game: result.game,
                drafts,
                sideboards,
            });
        }
        if self.phase == MatchPhase::Sideboarding && settled.is_none()
            || self.phase == MatchPhase::Playing && self.submitted.iter().any(Option::is_some)
        {
            return Err(Sessions::match_unavailable());
        }
        Ok(MatchState {
            id: self.id,
            opening,
            game: self.game,
            game_number: self.game_number,
            phase: self.phase,
            wins: self.wins,
            results,
            settled,
            committed: self.committed,
            remaining_ms: self.remaining_ms,
            submitted: self.submitted,
        })
    }
}

impl MatchSideboards {
    // The second lock and the next deal share a checkpoint. At a break at most
    // one seat can be locked. Derive its remainder again before the other seat
    // can use it to launch a game.
    fn check_locks(
        &self,
        submitted: &[Option<DeckSplit>; 2],
        additions: &[CardCounts; 2],
    ) -> Result<(), SessionError> {
        if submitted.iter().all(Option::is_some) {
            return Err(Sessions::match_unavailable());
        }
        for (i, locked) in submitted.iter().enumerate() {
            if let Some(split) = locked {
                let commit = self
                    .validate(Seat::ALL[i], &split.main, &additions[i], None)
                    .map_err(|_| Sessions::match_unavailable())?;
                if commit.split != *split {
                    return Err(Sessions::match_unavailable());
                }
            } else if !additions[i].is_empty() {
                return Err(Sessions::match_unavailable());
            }
        }
        Ok(())
    }
}

impl LiveMatch {
    pub(in crate::sessions) fn link(&self) -> Option<MatchGame> {
        let opening = self.0.files.first()?.clone();
        let live = self.lock();
        Some(MatchGame {
            opening,
            match_id: live.state.id,
            game: live.state.game,
            number: live.state.game_number,
        })
    }

    pub(crate) fn settled(&self) -> bool {
        self.lock().state.phase != MatchPhase::Playing
    }

    pub(crate) fn stage(&self, game: &Game) -> Result<(), SessionError> {
        let mut live = self.lock();
        let mut next = live.state.clone();
        // A concession queued before close still writes its result after the UI detaches.
        if !live.abandoned
            && next
                .settle(game)
                .map_err(|_| Sessions::match_unavailable())?
        {
            self.store(&live.state, &live.last, false, Some(&next))?;
            live.pending = Some(next);
        }
        Ok(())
    }

    pub(super) fn store(
        &self,
        state: &MatchState,
        last: &[Option<OutcomeView>; 2],
        abandoned: bool,
        pending: Option<&MatchState>,
    ) -> Result<(), SessionError> {
        let Some(replay) = &self.0.replay else {
            return Ok(());
        };
        let dir = replay.parent().ok_or_else(Sessions::match_unavailable)?;
        fs::create_dir_all(dir).map_err(SessionError::io(dir))?;
        let path = dir.join(&self.0.files[0]).with_extension("match.record");
        let record = Record {
            files: self.0.files.clone(),
            abandoned,
            opening: ReplayFile::dealt(&state.opening),
            last: last.clone(),
            state: Snapshot::from(state),
            pending: pending.map(Snapshot::from),
        };
        let bytes = serde_json::to_vec(&record).map_err(|_| Sessions::match_unavailable())?;
        write_atomic(&path, &bytes).map_err(SessionError::io(&path))
    }
}

/// Each game's replay remains playable separately. Only the current game is a save.
#[derive(Default)]
pub(in crate::sessions) struct Records {
    pub(in crate::sessions) active: BTreeMap<PathBuf, Record>,
    pub(in crate::sessions) previous: BTreeMap<PathBuf, PathBuf>,
}

impl Records {
    pub(in crate::sessions) fn read(dir: &Path) -> Self {
        let mut records = Self::default();
        let Ok(entries) = fs::read_dir(dir) else {
            return records;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.to_string_lossy().ends_with(".match.record") {
                continue;
            }
            let Some(mut record) = fs::read(&path)
                .ok()
                .and_then(|b| crate::json::from_bytes::<Record>(&b).ok())
            else {
                continue;
            };
            let Some((current, earlier)) = record.files.split_last() else {
                continue;
            };
            if record.files.iter().any(|name| {
                Path::new(name).file_name().and_then(|n| n.to_str()) != Some(name)
                    || !matches!(
                        crate::writer::split_generation(Path::new(name)),
                        Some((_, 0))
                    )
            }) || dir.join(&record.files[0]).with_extension("match.record") != path
                || record.state.game_number as usize != record.files.len()
            {
                continue;
            }
            let base = dir.join(current);
            for old in earlier {
                records.previous.insert(dir.join(old), base.clone());
            }
            record.reconcile(&base);
            records.active.insert(base, record);
        }
        records
    }
}

impl Record {
    fn matches(&self, file: &ReplayFile) -> bool {
        file.match_game.as_ref().is_some_and(|link| {
            link.opening == self.files[0]
                && link.match_id == self.state.id
                && link.game == self.state.game
                && link.number == self.state.game_number
        }) && file.seed
            == self
                .opening
                .seed
                .wrapping_add(u64::from(self.state.game_number - 1))
    }

    // Listing saves has no card table. It can still resolve an interrupted checkpoint
    // by identity without replaying decisions or mutating a live writer's files.
    fn reconcile(&mut self, base: &Path) {
        if let Some(next) = self.pending.take()
            && next.id == self.state.id
            && next.game == self.state.game
            && next.game_number == self.state.game_number
            && let Ok(bytes) = fs::read(base)
            && let Ok(file) = crate::json::from_bytes::<ReplayFile>(&bytes)
            && file.ended
            && self.matches(&file)
        {
            self.state = next;
        }
    }

    pub(in crate::sessions) fn over(&self) -> bool {
        self.abandoned || self.state.phase == MatchPhase::Finished
    }

    pub(in crate::sessions) fn resume(
        self,
        sessions: &Sessions,
        base: &Path,
        launch: bool,
    ) -> Result<Resumed, SessionError> {
        if self.over() {
            return Ok(Resumed::default());
        }
        let mut replay = None;
        for generation in 0..GENERATIONS {
            let path = generation_path(base, generation);
            if path.is_file() {
                let file = ReplayFile::load(&path, sessions.cards)?;
                if !self.matches(&file) {
                    return Err(Sessions::match_unavailable());
                }
                replay = Some(file);
                break;
            }
        }
        let state = self.state.restore(sessions, &self.opening)?;
        let session = state.game;
        let (game, first) = if let Some(file) = replay {
            // A replay with the right ID but different seats or lists would
            // show one player's cards to another or settle the wrong pool.
            let mut expected = state.game_start();
            if expected.sideboards.iter().all(Vec::is_empty) {
                expected.sideboards.clear();
            }
            let chooser = if state.phase == MatchPhase::Sideboarding {
                state.results.last().map(|result| result.chooser)
            } else {
                state.next_chooser()
            };
            if file.start()? != expected
                || file.carried_chooser != (state.game_number > 1)
                || chooser.is_some_and(|seat| Some(seat.get()) != file.chooser)
            {
                return Err(Sessions::match_unavailable());
            }
            let (game, view) = Game::from_replay_with_shortcuts(
                sessions.cards,
                &file,
                session,
                sessions.budget,
                sessions.shortcuts,
            )?;
            if file.ended != (state.phase == MatchPhase::Sideboarding)
                || file.ended != matches!(view.status, Status::Over { .. })
            {
                return Ok(Resumed::default());
            }
            (game, Some(view))
        } else {
            // The checkpoint precedes the worker's first save. Recreate that same deal.
            (
                Game::for_match(sessions.cards, &state, sessions.budget)?,
                None,
            )
        };
        if launch {
            let mut current = sessions.lock();
            sessions.ids.reserve_through(session);
            let series = MatchLaunch {
                feeds: Arc::new(Feeds::new(sessions, &state)),
                state,
                files: self.files,
                last: self.last,
            };
            sessions.launch_locked(
                &mut current,
                session,
                Some(series),
                Ok((game, first)),
                None,
                Some(base.to_owned()),
                true,
                serde_json::json!({"replay": base}),
            )?;
        }
        Ok(Resumed {
            session: launch.then_some(session),
            unfinished: true,
            moved_aside: 0,
        })
    }
}
