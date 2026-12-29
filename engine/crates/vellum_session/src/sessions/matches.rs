//! One coordinator per deal. The worker settles the table before it disappears.
//! The session lock serializes submissions, replacement and abandonment. The worker
//! only takes the inner lock, since an inline caller already holds the session lock.

mod storage;
pub(super) use storage::Records;
mod views;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use vellum_protocol::MatchLength;
use vellum_protocol::match_play::{
    MatchId, MatchPhase, SideboardAccepted, SideboardError, SideboardReply,
};
use vellum_protocol::sideboard::SideboardCommit;

use super::Sessions;
use crate::ipc::SubmitSideboardRequest;
use crate::protocol::OutcomeView;
use crate::{Game, MatchState, Seat, SessionError, SessionId, StartGame, journal};
use views::{Boards, Feeds};

pub(super) type Clock = dyn Fn(SessionId) -> Option<Instant> + Send + Sync;
const BREAK_MS: u64 = 140_000;

pub(super) type Checkpoint =
    dyn Fn(&MatchState, Option<&Path>, bool) -> Result<(), SessionError> + Send + Sync;

pub(super) struct MatchLaunch {
    pub(super) state: MatchState,
    files: Vec<String>,
    feeds: Arc<Feeds>,
    last: [Option<OutcomeView>; 2],
}

impl MatchLaunch {
    pub(super) fn opening(
        sessions: &Sessions,
        start: &StartGame,
        session: SessionId,
    ) -> Result<Self, SessionError> {
        let state = MatchState::new(MatchId(session.0), session, start.clone())
            .ok_or_else(Sessions::match_unavailable)?;
        // Each seat must have one controller, including a local human to drive the break.
        let mut seats = [false; 2];
        for seat in start
            .humans
            .iter()
            .chain(start.agents.iter().map(|(seat, _)| seat))
        {
            let Some(taken) = seats.get_mut(seat.index()) else {
                return Err(Sessions::match_unavailable());
            };
            if std::mem::replace(taken, true) {
                return Err(Sessions::match_unavailable());
            }
        }
        if start.humans.is_empty() || seats.contains(&false) {
            return Err(Sessions::match_unavailable());
        }
        Ok(Self {
            feeds: Arc::new(Feeds::new(sessions, &state)),
            state,
            last: [None, None],
            files: Vec::new(),
        })
    }
}

#[derive(Clone)]
pub(crate) struct LiveMatch(Arc<Deal>);

struct Deal {
    files: Vec<String>,
    session: SessionId,
    replay: Option<PathBuf>,
    checkpoint: Option<Arc<Checkpoint>>,
    feeds: Arc<Feeds>,
    clock: Option<Arc<Clock>>,
    coordinator: Mutex<Coordinator>,
}

struct Coordinator {
    deadline: Option<Instant>,
    pending: Option<MatchState>,
    state: MatchState,
    last: [Option<OutcomeView>; 2],
    boards: Option<Boards>,
    detached: bool,
    abandoned: bool,
}

impl LiveMatch {
    fn lock(&self) -> MutexGuard<'_, Coordinator> {
        self.0
            .coordinator
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn session(&self) -> SessionId {
        self.0.session
    }

    pub(super) fn over(&self) -> bool {
        self.lock().boards.is_some()
    }

    pub(super) fn finished(&self) -> bool {
        self.lock().state.phase == MatchPhase::Finished
    }

    pub(super) fn detach(&self) {
        self.lock().detached = true;
    }

    pub(super) fn abandon(&self) {
        let mut live = self.lock();
        live.detached = true;
        live.abandoned = true;
        if live.state.phase != MatchPhase::Finished
            && let Err(error) = self.save(&live.state, &live.last, true)
        {
            journal::write_failed("match", &error);
        }
    }

    fn save(
        &self,
        state: &MatchState,
        last: &[Option<OutcomeView>; 2],
        abandoned: bool,
    ) -> Result<(), SessionError> {
        if let Some(checkpoint) = &self.0.checkpoint {
            checkpoint(state, self.0.replay.as_deref(), abandoned)?;
        }
        self.store(state, last, abandoned, None)
    }
}

impl Sessions {
    /// Checkpoint each accepted match transition before it becomes visible. The path
    /// identifies this game's replay. The flag marks an explicit abandonment, never
    /// an application exit. The callback runs under the transition lock and must
    /// not call back into these sessions.
    #[must_use]
    pub fn with_match_checkpoint(
        mut self,
        checkpoint: impl Fn(&MatchState, Option<&Path>, bool) -> Result<(), SessionError>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.checkpoint = Some(Arc::new(checkpoint));
        self
    }

    /// The host supplies monotonic time only for the session its room is playing.
    #[must_use]
    pub fn with_sideboard_clock(
        mut self,
        clock: impl Fn(SessionId) -> Option<Instant> + Send + Sync + 'static,
    ) -> Self {
        self.sideboard_clock = Some(Arc::new(clock));
        self
    }

    /// Starts a match with an already resolved opening deal.
    pub fn start_match(&self, opening: &StartGame) -> Result<(MatchId, SessionId), SessionError> {
        let game = self.start_seeded(opening, MatchLength::BestOfThree, None, None, |_| Ok(()))?;
        Ok((MatchId(game.0), game))
    }

    pub(super) fn begin_match_game(
        &self,
        launch: MatchLaunch,
        replay: Option<PathBuf>,
    ) -> Result<LiveMatch, SessionError> {
        let MatchLaunch {
            state,
            last,
            feeds,
            mut files,
        } = launch;
        if let Some(path) = &replay {
            let name = path
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(Self::match_unavailable)?;
            if files.last().is_none_or(|file| file != name) {
                files.push(name.to_owned());
            }
        }
        let series = LiveMatch(Arc::new(Deal {
            files,
            session: state.game,
            replay,
            checkpoint: self.checkpoint.clone(),
            feeds,
            clock: self.sideboard_clock.clone(),
            coordinator: Mutex::new(Coordinator {
                deadline: None,
                state,
                last,
                boards: None,
                pending: None,
                detached: false,
                abandoned: false,
            }),
        }));
        {
            let live = series.lock();
            series.save(&live.state, &live.last, false)?;
        }
        Ok(series)
    }

    /// Submits for the local human.
    pub fn submit_sideboard(&self, request: &SubmitSideboardRequest) -> SideboardReply {
        self.submit(None, request)
    }

    /// Submits for the human seat authenticated by the host.
    pub fn submit_sideboard_as(
        &self,
        seat: Seat,
        request: &SubmitSideboardRequest,
    ) -> SideboardReply {
        self.submit(Some(seat), request)
    }

    fn submit(&self, seat: Option<Seat>, request: &SubmitSideboardRequest) -> SideboardReply {
        self.update_break(Some((seat, request)))?
            .ok_or(SideboardError::StaleGame)
    }

    /// Refresh both seats once per displayed second, even if the guest is offline.
    pub fn tick_sideboard(&self) -> Result<(), SideboardError> {
        self.update_break(None).map(|_| ())
    }

    // Sample time under the same lock that accepts Done and replaces a deal.
    fn update_break(
        &self,
        submission: Option<(Option<Seat>, &SubmitSideboardRequest)>,
    ) -> Result<Option<SideboardAccepted>, SideboardError> {
        let mut current = self.lock();
        let Some(series) = current.series.clone() else {
            return if submission.is_some() {
                Err(SideboardError::Unavailable)
            } else {
                Ok(None)
            };
        };
        let mut live = series.lock();
        let state = &live.state;
        let remaining = live.deadline.and_then(|deadline| {
            let now = series.0.clock.as_ref()?(state.game)?;
            Some(
                u64::try_from(deadline.saturating_duration_since(now).as_millis())
                    .unwrap_or(BREAK_MS),
            )
        });
        if submission.is_none()
            && remaining.is_none_or(|ms| {
                ms != 0
                    && Some(ms.div_ceil(1000))
                        == state.remaining_ms.map(|saved| saved.div_ceil(1000))
            })
        {
            return Ok(None);
        }
        let mut next = state.clone();
        next.remaining_ms = remaining;
        let accepted = if remaining == Some(0) {
            for seat in [Seat::ALL[0], Seat::ALL[1]] {
                if next.submitted[seat.index()].is_none() {
                    let fallback = state
                        .sideboards()?
                        .fallback(seat)
                        .ok_or(SideboardError::Unavailable)?;
                    next.lock_split(seat, fallback.clone());
                }
            }
            None
        } else if let Some((seat, request)) = submission {
            let (seat, commit, accepted) = live.validate(seat, request)?;
            if state.submitted[seat.index()].is_some() {
                return Ok(Some(accepted));
            }
            next.lock_split(seat, commit);
            Some(accepted)
        } else {
            None
        };

        if next.submitted.iter().all(Option::is_some) {
            let session = self.ids.allocate();
            if !next.advance(state.game, session) {
                return Err(SideboardError::StaleGame);
            }
            let launch = MatchLaunch {
                state: next,
                files: series.0.files.clone(),
                feeds: series.0.feeds.clone(),
                last: live.last.clone(),
            };
            drop(live);
            let start = launch.state.game_start();
            self.deal(
                &mut current,
                session,
                &start,
                Some(launch),
                None,
                None,
                |_| Ok(()),
            )
            .map_err(|error| SideboardError::Session { error })?;
        } else {
            series
                .save(&next, &live.last, false)
                .map_err(|error| SideboardError::Session { error })?;
            live.state = next;
            let updates = live.refresh();
            let send = series.0.feeds.enqueue(updates);
            drop(live);
            drop(current);
            if send {
                series.0.feeds.drain();
            }
        }
        Ok(accepted)
    }
}

impl Coordinator {
    fn start_clock(&mut self, now: Instant) {
        let state = self.pending.as_mut().unwrap_or(&mut self.state);
        if state.phase == MatchPhase::Sideboarding {
            let ms = state.remaining_ms.unwrap_or(BREAK_MS).min(BREAK_MS);
            state.remaining_ms = Some(ms);
            self.deadline = Some(now + Duration::from_millis(ms));
        }
    }

    fn validate(
        &self,
        seat: Option<Seat>,
        request: &SubmitSideboardRequest,
    ) -> Result<(Seat, SideboardCommit, SideboardAccepted), SideboardError> {
        let state = &self.state;
        if request.match_id != state.id {
            return Err(SideboardError::StaleMatch);
        }
        if request.completed_game != state.game_number {
            return Err(SideboardError::StaleGame);
        }
        if state.phase != MatchPhase::Sideboarding {
            return Err(SideboardError::NotSideboarding);
        }
        // On resume the worker still has to publish the terminal board before
        // a readiness update can be drawn or a second lock can replace it.
        if self.boards.is_none() {
            return Err(SideboardError::Unavailable);
        }
        let seat = seat.unwrap_or(state.opening.humans[0]);
        if !state.opening.humans.contains(&seat) {
            return Err(SideboardError::Unavailable);
        }
        let index = seat.index();
        let commit = state.sideboards()?.validate(
            seat,
            &request.main,
            &request.basic_additions,
            state.submitted[1 - index].as_ref(),
        )?;
        let accepted = SideboardAccepted {
            match_id: state.id,
            completed_game: state.game_number,
            locked: commit.split.clone(),
        };
        if let Some(locked) = &state.submitted[index]
            && locked != &commit.split
        {
            return Err(SideboardError::AlreadySubmitted);
        }
        Ok((seat, commit, accepted))
    }
}

impl MatchState {
    fn sideboards(&self) -> Result<&crate::match_play::MatchSideboards, SideboardError> {
        self.settled
            .as_ref()
            .and_then(|s| s.sideboards.as_ref())
            .ok_or(SideboardError::Unavailable)
    }

    fn lock_split(&mut self, seat: Seat, commit: SideboardCommit) {
        self.results
            .last_mut()
            .expect("a break follows a game")
            .basic_additions[seat.index()] = commit.basic_additions;
        self.submitted[seat.index()] = Some(commit.split);
    }

    fn settle(&mut self, game: &Game) -> Result<bool, SideboardError> {
        if !self.finish_game(game)? {
            return Ok(false);
        }
        if self.phase == MatchPhase::Sideboarding
            && let Some(&(seat, _)) = self.opening.agents.first()
        {
            let commit = self
                .sideboards()?
                .recommend_for_ai(seat)
                .ok_or(SideboardError::Unavailable)?;
            self.lock_split(seat, commit);
        }
        Ok(true)
    }
}
