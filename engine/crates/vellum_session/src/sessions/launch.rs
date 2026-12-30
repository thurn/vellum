//! Prepare a game completely before replacing the current game or sideboard editor.

use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use vellum_protocol::MatchLength;

use super::matches::MatchLaunch;
use super::{CURRENT_REPLAY, Current, Sessions, build_commit};
use crate::session::GameSession;
use crate::{Game, GameUpdate, HandOver, PlayerView, SessionError, SessionId, StartGame, journal};

impl Sessions {
    pub(super) fn start_seeded(
        &self,
        start: &StartGame,
        length: MatchLength,
        stand_in: Option<&str>,
        hand_over: Option<HandOver>,
        prepare: impl FnOnce(&mut Game) -> Result<(), SessionError>,
    ) -> Result<SessionId, SessionError> {
        let mut current = self.lock();
        let session = self.ids.allocate();
        let series = match length {
            MatchLength::One => None,
            MatchLength::BestOfThree => Some(MatchLaunch::opening(self, start, session)?),
        };
        self.deal(
            &mut current,
            session,
            start,
            series,
            stand_in,
            hand_over,
            prepare,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn deal(
        &self,
        current: &mut Current,
        session: SessionId,
        start: &StartGame,
        series: Option<MatchLaunch>,
        stand_in: Option<&str>,
        hand_over: Option<HandOver>,
        prepare: impl FnOnce(&mut Game) -> Result<(), SessionError>,
    ) -> Result<SessionId, SessionError> {
        let replay = self.replay_path(start.seed);
        let about = json!({
            "seed": start.seed,
            "agents": start.agents.iter().map(|(seat, name)| (seat.get(), name)).collect::<Vec<_>>(),
            "humans": start.humans.iter().map(|seat| seat.get()).collect::<Vec<_>>(),
            "standIn": stand_in,
            "replay": replay,
        });
        let game = match &series {
            Some(series) => Game::for_match(self.cards, &series.state, self.budget),
            None => Game::with_budget(self.cards, start, session, self.budget),
        };
        self.launch_locked(
            current,
            session,
            series,
            game.and_then(|mut game| {
                prepare(&mut game)?;
                if let Some(hand_over) = hand_over {
                    game.hand_over_when(hand_over);
                }
                Ok((game, None))
            }),
            stand_in,
            replay,
            true,
            about,
        )
    }

    /// Starts a game, writing its replay file to `replay`, if given, and emitting first the
    /// view the game was built with, if any (a resumed game's). A `seeded` game keeps its
    /// latest replay for a bug report and records this build in it; a prepared game has none
    /// that would reproduce it.
    pub(super) fn launch(
        &self,
        game: impl FnOnce(SessionId) -> Result<(Game, Option<PlayerView>), SessionError>,
        stand_in: Option<&str>,
        replay: Option<PathBuf>,
        seeded: bool,
        about: serde_json::Value,
    ) -> Result<SessionId, SessionError> {
        let mut current = self.lock();
        let session = self.ids.allocate();
        self.launch_locked(
            &mut current,
            session,
            None,
            game(session),
            stand_in,
            replay,
            seeded,
            about,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn launch_locked(
        &self,
        current: &mut Current,
        session: SessionId,
        series: Option<MatchLaunch>,
        game: Result<(Game, Option<PlayerView>), SessionError>,
        stand_in: Option<&str>,
        replay: Option<PathBuf>,
        seeded: bool,
        mut about: serde_json::Value,
    ) -> Result<SessionId, SessionError> {
        about["session"] = json!(session.0);
        let started = game.and_then(|(mut game, first)| {
            game.keep_shortcuts(self.shortcuts);
            if let Some(script) = self.scripted_opening {
                game.script_opening(script(game.replay().seed));
            }
            if !self.checks_engine {
                game.leave_engine_unchecked();
            }
            about["shortcuts"] = json!(game.shortcuts().len());
            if series.is_none() {
                self.watch_seats(&mut game, session);
            }
            if let Some(name) = stand_in {
                game.set_stand_in_with_budget(name, self.budget)?;
            }
            if seeded {
                game.set_commit(build_commit().to_owned());
            }
            Ok((game, first))
        });
        let (mut game, first) = match started {
            Ok(game) => game,
            Err(e) => {
                about["error"] = json!(e.to_string());
                journal::warn("session", "game failed to start", about);
                return Err(e);
            }
        };
        let match_id = series.as_ref().map(|launch| launch.state.id);
        let series = series
            .map(|launch| self.begin_match_game(launch, replay.clone()))
            .transpose()?;
        if let Some(link) = series.as_ref().and_then(super::LiveMatch::link) {
            game.link_match(link);
        }
        // Keep the old game until setup succeeds, then stop it before the new one can emit.
        if let Some((old, _)) = &current.game {
            journal::info("session", "game replaced", json!({ "session": old.0 }));
        }
        current.retire();
        current.series.clone_from(&series);
        current.replay = None;
        current.moves = None;
        current.forgotten = None;
        journal::info("session", "game started", about);
        let moves = game.agent_moves();
        if let Some(on_moves) = self.on_moves.clone() {
            (moves.lock().unwrap_or_else(PoisonError::into_inner))
                .tell(Box::new(move |m| on_moves(session, m)));
        }
        let latest_replay = seeded.then(|| Arc::new(Mutex::new(Some(game.replay().clone()))));
        let ledger = if seeded && stand_in.is_none() && (first.is_none() || replay.is_some()) {
            self.ledger.clone()
        } else {
            None
        };
        // Weak, so that dropping these sessions still drops the game and stops its thread.
        let forget = Arc::downgrade(&self.current);
        let stopped = self.stopped.clone();
        let finished = match (&self.finished, &replay) {
            (Some(finished), Some(_)) if seeded && stand_in.is_none() => {
                let finished = Arc::clone(finished);
                Some(Box::new(move |path: &Path| finished(path)) as crate::session::Finished)
            }
            _ => None,
        };
        if let Some(on_started) = &self.on_started {
            on_started(
                session,
                replay.as_deref(),
                first.is_some(),
                match_id,
                &game.replay().mode_id,
            );
        }
        CURRENT_REPLAY
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone_from(&replay);
        let game = GameSession::start(
            game,
            first,
            replay,
            latest_replay.clone(),
            ledger,
            finished,
            Box::new(move |session| {
                // The game may have been replaced while the panic handler waited for the lock.
                let forgotten = Weak::upgrade(&forget).is_some_and(|current| {
                    current
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .forget(session)
                });
                if forgotten && let Some(stopped) = stopped {
                    stopped(session);
                }
            }),
            Arc::clone(&self.status),
            self.inline,
            series,
            self.emitter(session),
        );
        current.game = Some((session, game));
        current.replay = latest_replay;
        current.moves = Some(moves);
        Ok(session)
    }

    fn emitter(&self, session: SessionId) -> impl FnMut(PlayerView) + Send + 'static {
        let emit = Arc::clone(&self.emit);
        let latest = Arc::clone(&self.latest);
        move |view| {
            let update = GameUpdate { session, view };
            {
                let mut latest = latest.lock().unwrap_or_else(PoisonError::into_inner);
                // A replaced game's thread may emit once more as the next one starts.
                if latest.as_ref().is_none_or(|l| l.session <= session) {
                    *latest = Some(update.clone());
                }
            }
            emit(update);
        }
    }
}
