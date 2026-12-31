//! The seats of a game: the human's, which they may leave in a game of more than two, and
//! the agent that plays each of the others.

use std::sync::Arc;
use std::time::Instant;

use serde_json::json;
use vellum_engine::event::LossCause;
use vellum_engine::{Choice, Large, PlayerSet, Seat, Small};
use vellum_search::{Agent, AgentDecision, GameAgent};

use crate::ai::{self, AgentMove, AgentMoves, SearchView};
use crate::journal;
use crate::protocol::PlayerView;
use crate::replay::Entry;

use super::{At, Boards, Game, Open, on_board};

/// The agent that plays one seat.
pub(super) struct SeatAgent {
    pub(super) seat: Seat,
    pub(super) agent: Box<dyn GameAgent + Send>,
    /// The index among the agent's own of its next decision: how many of its decisions the
    /// game has applied, whether the agent made them or a replay answered them from the record,
    /// so a game resumed from its save asks the agent the decision it would have been asked
    /// had it never stopped.
    pub(super) next: AgentDecision,
}

impl Game {
    /// The view of the seat after the viewer's in turn order, with its script: what a review
    /// game publishes beside the human's, and what the fuzz test checks. At a table of two it
    /// is the human's opponent's.
    pub fn opponent_view(&mut self) -> PlayerView {
        let next = on_board!(&self.board, b => b.state.next_player(self.viewer));
        self.draw_for(next)
    }

    /// The view of `seat` of the latest update, with its script.
    pub fn view_for(&mut self, seat: Seat) -> PlayerView {
        self.draw_for(seat)
    }

    /// The local human's seat, whose views [`Game::next_view`] draws, if the game has a human:
    /// none in a game every seat of which an agent plays.
    pub fn human(&self) -> Option<Seat> {
        self.humans.first().copied()
    }

    /// The seats humans play, the local human's first ([`crate::StartGame::humans`]).
    pub fn humans(&self) -> &[Seat] {
        &self.humans
    }

    /// Whether `seat` is a human's who answers its decisions: one they have not handed to the
    /// agent ([`Game::hand_to_agent`]).
    pub(super) fn human_decides(&self, seat: Seat) -> bool {
        self.humans.contains(&seat) && !self.handed.contains(seat)
    }

    /// The seat that answers `open`, a human's open decision: the decider of the engine's
    /// decision, and at a halt the active player, whose turn it halts ([`Game::halts`]).
    pub(super) fn open_seat(&self, open: &Open) -> Seat {
        match open {
            Open::Decision(d) => d.decider,
            Open::Halt => self.board.turn().active(),
            Open::Proposal(seat) => *seat,
        }
    }

    /// The seat the open halt is for, if a halt is open: the active player's, whose turn it
    /// halts.
    pub(super) fn halted_seat(&self) -> Option<Seat> {
        match &self.at {
            At::Human(_, open @ Open::Halt) => Some(self.open_seat(open)),
            _ => None,
        }
    }

    /// Everyone who won the game ([`vellum_engine::State::winners`]): a team wins together.
    pub(crate) fn winners(&self) -> PlayerSet {
        on_board!(&self.board, b => b.state.winners())
    }

    /// Whether `seat` has left the game, which goes on without them (a game of more than
    /// two): its human watches it from their seat, and is asked nothing more.
    pub(super) fn has_left(&self, seat: Seat) -> bool {
        on_board!(&self.board, b => !b.state.players().contains(seat))
    }

    /// Whether every human seat has left the game, which goes on without them (a game of more
    /// than two): the game has ended for its humans, though not over. False in a game with no
    /// human.
    pub fn every_human_left(&self) -> bool {
        !self.humans.is_empty() && self.humans.iter().all(|&seat| self.has_left(seat))
    }

    /// Sends the view of the latest update of each human seat after the viewer's to `emit`,
    /// with its script, just after the viewer's own: what a remote player at that seat is
    /// shown. The game plays as it would without it.
    pub(crate) fn watch_seats(&mut self, emit: crate::SeatViews) {
        self.seat_views = Some(emit);
    }

    /// Draws and sends the views [`Game::watch_across`] and [`Game::watch_seats`] ask for,
    /// each seat's once, so that each event appears in one of its views.
    pub(crate) fn publish_seats(&mut self) {
        let across = (self.across.is_some())
            .then(|| on_board!(&self.board, b => b.state.next_player(self.viewer)));
        let seats: Vec<Seat> = if self.seat_views.is_some() {
            self.humans.iter().skip(1).copied().collect()
        } else {
            Vec::new()
        };
        let mut drawn: Vec<(Seat, PlayerView)> = Vec::new();
        for seat in across.into_iter().chain(seats.iter().copied()) {
            if !drawn.iter().any(|(s, _)| *s == seat) {
                let view = self.draw_for(seat);
                drawn.push((seat, view));
            }
        }
        let view_of = |seat: Seat| {
            (drawn.iter())
                .find(|(s, _)| *s == seat)
                .map(|(_, view)| view.clone())
                .expect("each seat's view is drawn")
        };
        if let (Some(emit), Some(seat)) = (&self.across, across) {
            emit(view_of(seat));
        }
        if let Some(emit) = &self.seat_views {
            for &seat in &seats {
                emit(seat, view_of(seat));
            }
        }
    }

    /// What ends each AI seat's search, in seat order ([`crate::ai::effort`]): a time limit
    /// in a game of more than two players, a step budget in a game of two. Empty for a game
    /// set up from a prepared position, whose agents have no names.
    pub fn efforts(&self) -> Vec<(Seat, vellum_search::Effort)> {
        let seats = self.replay.decks.len();
        (self.replay.agents.iter())
            .filter_map(|(seat, name)| {
                Some((Seat::try_new(*seat)?, crate::ai::effort(name, seats)))
            })
            .collect()
    }

    /// The agent of `seat`.
    pub(super) fn agent(&self, seat: Seat) -> &SeatAgent {
        (self.agents.iter())
            .find(|a| a.seat == seat)
            .expect("an agent plays each seat the human does not")
    }

    /// [`Game::agent`], to change.
    pub(super) fn agent_mut(&mut self, seat: Seat) -> &mut SeatAgent {
        (self.agents.iter_mut())
            .find(|a| a.seat == seat)
            .expect("an agent plays each seat the human does not")
    }

    /// Keeps the agent's decision just made, with its search, and journals it.
    pub(super) fn note_agent_move(
        &mut self,
        seat: Seat,
        kind: crate::protocol::Kind,
        candidates: Vec<String>,
        c: Choice,
        started: Instant,
    ) {
        let agent = &*self.agent(seat).agent;
        let search = match &self.board {
            Boards::Small(_) => Agent::<Small>::last_search(agent),
            Boards::Large(_) => Agent::<Large>::last_search(agent),
        }
        .map(SearchView::of);
        let name = (self.replay.agents.iter())
            .find(|(s, _)| *s == seat.get())
            .map(|(_, name)| name.clone())
            .or_else(|| (self.handed.contains(seat)).then(|| vellum_search::CHAMPION.to_owned()));
        let turn = self.board.turn();
        let (ms, wall_ms) = ai::times(started);
        let (candidates, chosen) = match c {
            Choice::Index(index) => (candidates, index),
            Choice::Number(n) => (vec![n.to_string()], 0),
        };
        let m = AgentMove {
            log: self.replay.log.len(),
            turn: turn.number(),
            step: turn.step().into(),
            kind,
            candidates,
            chosen,
            ms,
            wall_ms,
            search,
        };
        journal::debug(
            "ai",
            m.candidates
                .get(usize::from(chosen))
                .cloned()
                .unwrap_or_default(),
            json!({
                "session": self.session.0,
                "log": m.log,
                "kind": m.kind,
                "candidates": m.candidates.len(),
                "ms": m.ms,
                "wallMs": m.wall_ms,
                "agent": name,
                "seat": seat.get(),
                "rollouts": m.search.as_ref().map(|s| s.rollouts),
            }),
        );
        ai::keep(&self.moves, m);
    }

    /// The agent's latest decisions, shared: the session reads them for a report.
    pub fn agent_moves(&self) -> AgentMoves {
        Arc::clone(&self.moves)
    }

    /// Whether a concession from `seat` has nothing to take while another human plays on:
    /// no human plays `seat`, or theirs has left the game already.
    pub(crate) fn concedes_nothing(&self, seat: Seat) -> bool {
        (!self.humans.contains(&seat) || self.has_left(seat))
            && self.humans.iter().any(|&human| !self.has_left(human))
    }

    /// The local human concedes the active game ([`Game::concede_as`] their seat).
    pub fn concede(&mut self) -> Option<PlayerView> {
        self.concede_as(self.viewer)
    }

    /// The human at `seat` concedes the active game. A concession is taken where the game
    /// waits on a decision, a human's or an agent's (before the agent thinks), which a replay
    /// finds again. A cast in progress is taken back first ([`Game::cancel`]). After a subgame
    /// concession, the next view resumes the suspended game. Returns the local human's view.
    pub fn concede_as(&mut self, seat: Seat) -> Option<PlayerView> {
        // A human who has left the game watches it from their seat, and a game of agents alone
        // has nobody to concede: once no human is left in the game, a concession ends the
        // watching, and the game stops. While another human plays on, it does nothing.
        if !self.humans.contains(&seat) || self.has_left(seat) {
            if self.concedes_nothing(seat) {
                return None;
            }
            if matches!(self.at, At::Over { .. } | At::Stopped) {
                return None;
            }
            self.at = At::Stopped;
            return Some(self.view());
        }
        self.concede_playing_seat(seat)
    }

    pub(super) fn concede_playing_seat(&mut self, seat: Seat) -> Option<PlayerView> {
        // A stopped game stands at the agent's decision it did not make, where a concession
        // is taken as at any agent decision: a session that closes stops its game, and the
        // human's concession still ends it.
        if !matches!(self.at, At::Agent(_) | At::Human(..) | At::Stopped) {
            return None;
        }
        // A proposal waiting on answers is withdrawn: the game goes on from the proposer's
        // decision, which the choice log is still at.
        self.withdraw_proposal();
        if self.cancellable() {
            self.cancel().expect("a cancellable cast can be taken back");
            // That view is never sent: the end starts each screen over.
            self.screens = Default::default();
        }
        self.before_cast = None;
        on_board!(&mut self.board, b => vellum_engine::concede(&mut b.state, &self.table, &mut b.scratch, seat));
        self.replay.log.push(Entry::Concede { seat: seat.get() });
        if self.board.subgame_depth() > 0 {
            self.at = At::Playing;
            return Some(self.view());
        }
        // In a game of more than two, the seat leaves it and the others play on (see
        // [CR 800.4a](https://yawgatog.com/resources/magic-rules/#R8004a)): "When a player
        // leaves the game, all objects ... owned by that player leave the game".
        let Some(outcome) = self.board.outcome() else {
            self.at = At::Playing;
            return Some(self.view());
        };
        self.at = At::Over {
            outcome,
            cause: Some(LossCause::Concede),
            hurt_by: None,
        };
        Some(self.view())
    }
}
