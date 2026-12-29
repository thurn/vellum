//! Each board is drawn from its own seat. A readiness change reuses the finished
//! boards without replaying their final events or animations.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use vellum_protocol::match_play::{
    MatchPhase, MatchReadiness, MatchView, MatchWins, SideboardView,
};

use super::{Coordinator, LiveMatch};
use crate::sessions::{Emit, SeatEmit};
use crate::{Game, GameUpdate, MatchState, PlayerView, Seat, Sessions, Status, journal};

#[derive(Clone)]
pub(super) struct Boards {
    local: GameUpdate,
    other: Option<GameUpdate>,
}

pub(super) struct Feeds {
    local: Seat,
    other: Seat,
    emit: Arc<Emit>,
    across: Option<Arc<Emit>>,
    guest: Option<Arc<SeatEmit>>,
    latest: Arc<Mutex<Option<GameUpdate>>>,
    pending: Mutex<Pending>,
}

#[derive(Default)]
struct Pending {
    sending: bool,
    queue: VecDeque<Boards>,
}

impl Feeds {
    pub(super) fn new(sessions: &Sessions, state: &MatchState) -> Self {
        let local = state.opening.humans[0];
        let other = Seat::ALL[1 - local.index()];
        let guest = if state.opening.humans.contains(&other) {
            sessions.seat_callback()
        } else {
            None
        };
        Self {
            local,
            other,
            emit: sessions.emit.clone(),
            across: sessions.across.clone(),
            guest,
            latest: sessions.latest.clone(),
            pending: Mutex::default(),
        }
    }

    // A guest can submit as soon as its terminal view arrives, before the local
    // callback runs. Keep that readiness update behind both terminal views.
    pub(super) fn enqueue(&self, boards: Boards) -> bool {
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        let mut latest = self.latest.lock().unwrap_or_else(PoisonError::into_inner);
        *latest = Some(boards.local.clone());
        pending.queue.push_back(boards);
        !std::mem::replace(&mut pending.sending, true)
    }

    pub(super) fn drain(&self) {
        loop {
            let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
            let Some(boards) = pending.queue.pop_front() else {
                pending.sending = false;
                return;
            };
            drop(pending);
            if let Some(other) = boards.other {
                if let Some(across) = &self.across {
                    across(other.clone());
                }
                if let Some(guest) = &self.guest {
                    guest(self.other, other);
                }
            }
            (self.emit)(boards.local);
        }
    }
}

impl LiveMatch {
    pub(crate) fn publish(&self, game: &mut Game, view: PlayerView) {
        let feeds = &self.0.feeds;
        let over = matches!(view.status, Status::Over { .. });
        let session = game.session();
        let other = (feeds.guest.is_some() || feeds.across.is_some()).then(|| {
            let mut other = game.view_for(feeds.other);
            // A failed save stops publication for both seats, even though the
            // engine can already draw the final board from the other side.
            if matches!(view.status, Status::Stopped) {
                other.status = Status::Stopped;
            }
            GameUpdate {
                session,
                view: other,
            }
        });
        let mut boards = Boards {
            local: GameUpdate { session, view },
            other,
        };
        let mut live = self.lock();
        if live.detached || live.boards.is_some() {
            return;
        }
        if over && (live.state.phase == MatchPhase::Sideboarding || live.pending.is_some()) {
            boards.each(feeds.local, |seat, view| {
                if let Status::Over { outcome } = &view.status {
                    live.last[seat.index()] = Some(outcome.clone());
                }
            });
        }
        // A resumed editor gets its saved budget on this process's clock.
        if over && let Some(now) = self.0.clock.as_ref().and_then(|clock| clock(session)) {
            live.start_clock(now);
        }
        if over && let Some(next) = live.pending.take() {
            match self.save(&next, &live.last, false) {
                Ok(()) => live.state = next,
                Err(error) => {
                    live.deadline = None;
                    journal::error(
                        "session",
                        "match settlement failed",
                        serde_json::json!(error),
                    );
                    boards.each(feeds.local, |_, view| view.status = Status::Stopped);
                }
            }
        }
        live.project(&mut boards);
        if over {
            live.boards = Some(boards.clone());
        }
        let send = feeds.enqueue(boards);
        drop(live);
        if send {
            feeds.drain();
        }
    }
}

impl Boards {
    fn each(&mut self, local: Seat, mut f: impl FnMut(Seat, &mut PlayerView)) {
        f(local, &mut self.local.view);
        if let Some(other) = &mut self.other {
            f(Seat::ALL[1 - local.index()], &mut other.view);
        }
    }
}

impl Coordinator {
    pub(super) fn refresh(&self) -> Boards {
        let mut boards = self
            .boards
            .clone()
            .expect("the editor has a completed game");
        boards.each(self.state.opening.humans[0], |_, view| {
            view.events.clear();
            view.script = None;
            view.undone = false;
        });
        self.project(&mut boards);
        boards
    }

    fn project(&self, boards: &mut Boards) {
        let state = &self.state;
        boards.each(state.opening.humans[0], |seat, view| {
            let i = seat.index();
            let sideboard = (state.phase == MatchPhase::Sideboarding).then(|| {
                let settled = state.settled.as_ref().expect("a break has settled pools");
                let pool = settled
                    .sideboards
                    .as_ref()
                    .and_then(|s| s.pool(seat))
                    .expect("a break has a pool for each seat");
                SideboardView {
                    opening: settled.drafts[i].clone(),
                    constraints: pool.constraints(),
                    locked: state.submitted[i].clone(),
                }
            });
            view.match_view = Some(MatchView {
                match_id: state.id,
                game_number: state.game_number,
                phase: state.phase,
                wins: MatchWins {
                    you: state.wins[i],
                    opponent: state.wins[1 - i],
                },
                readiness: MatchReadiness {
                    you: state.submitted[i].is_some(),
                    opponent: state.submitted[1 - i].is_some(),
                },
                last_result: self.last[i].clone(),
                changes: state.results.last().map_or_default(|r| r.changes_for(seat)),
                sideboard,
                remaining_ms: state.remaining_ms,
            });
        });
    }
}
