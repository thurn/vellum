//! The seats of several humans in one game: where the views of each human seat after the
//! first go ([`Sessions::set_seat_views`]), and the commands that act for a named seat. Each
//! command without a seat acts for the first human seat ([`crate::StartGame::humans`]).

use std::sync::{Arc, PoisonError};

use serde_json::json;
use vellum_engine::Seat;

use super::shortcuts::proposal_data;
use super::{Current, SeatEmit, Sessions};
use crate::game::Game;
use crate::ipc::{ChooseRequest, ProposeRequest};
use crate::prompt::{ClickReply, ClickRequest};
use crate::protocol::{DecisionId, SessionId, StopsSetting};
use crate::session::GameSession;
use crate::{GameUpdate, SessionError, journal};

impl Sessions {
    /// Sends `views` the view of every update of each human seat after the first, with the
    /// seat, in games started or resumed from now on: at the game's start, as each step
    /// begins, at each of that seat's decisions and at the end, as the first seat's views go
    /// to the sessions' own callback. Each of the engine's events appears in exactly one of a
    /// seat's views.
    pub fn set_seat_views(&self, views: Box<dyn Fn(Seat, GameUpdate) + Send + Sync>) {
        *self
            .seat_views
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(Arc::from(views));
    }

    pub(super) fn seat_callback(&self) -> Option<Arc<SeatEmit>> {
        self.seat_views
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Sends `game`'s views of the seats other than the first human's where these sessions
    /// send them: the seat across the table's ([`Sessions::with_across`]) and each other human
    /// seat's ([`Sessions::set_seat_views`]).
    pub(super) fn watch_seats(&self, game: &mut Game, session: SessionId) {
        if let Some(across) = &self.across {
            let across = Arc::clone(across);
            game.watch_across(Box::new(move |view| across(GameUpdate { session, view })));
        }
        if let Some(seats) = self.seat_callback() {
            game.watch_seats(Box::new(move |seat, view| {
                seats(seat, GameUpdate { session, view });
            }));
        }
    }

    /// [`Sessions::choose`] from the human at `seat`. A decision another seat answers is
    /// refused ([`SessionError::NotYourDecision`]).
    pub fn choose_as(&self, seat: Seat, request: ChooseRequest) -> Result<(), SessionError> {
        let data = json!({
            "seat": seat.get(),
            "decision": request.decision.seq,
            "index": request.index.0,
            "continuation": request.continuation.unwrap_or(false),
        });
        self.with("choose", data, request.decision.session, |game| {
            game.choose_as(seat, request)
        })
    }

    /// [`Sessions::click`] from the human at `seat`.
    pub fn click_as(&self, seat: Seat, request: ClickRequest) -> Result<ClickReply, SessionError> {
        let data = json!({
            "seat": seat.get(),
            "decision": request.decision.seq,
            "revision": request.revision,
        });
        let (reply, received) = std::sync::mpsc::channel();
        self.with("click", data, request.decision.session, |game| {
            game.send_click_as(seat, request, reply)
        })?;
        received.recv().map_err(|_| SessionError::Ended)?
    }

    /// [`Sessions::cancel`] from the human at `seat`.
    pub fn cancel_as(&self, seat: Seat, decision: DecisionId) -> Result<(), SessionError> {
        let data = json!({ "seat": seat.get(), "decision": decision.seq });
        self.with("cancel", data, decision.session, |game| {
            game.cancel_as(seat, decision)
        })
    }

    /// [`Sessions::undo`] from the human at `seat`.
    pub fn undo_as(&self, seat: Seat, decision: DecisionId) -> Result<(), SessionError> {
        let data = json!({ "seat": seat.get(), "decision": decision.seq });
        self.with("undo", data, decision.session, |game| {
            game.undo_as(seat, decision)
        })
    }

    /// [`Sessions::pass_on`] from the human at `seat`.
    pub fn pass_on_as(&self, seat: Seat, decision: DecisionId) -> Result<(), SessionError> {
        let data = json!({ "seat": seat.get(), "decision": decision.seq });
        self.with("pass_on", data, decision.session, |game| {
            game.pass_on_as(seat, decision)
        })
    }

    /// [`Sessions::delegate`] from the human at `seat`: the AI answers from that seat, with
    /// only what it can see.
    pub fn delegate_as(&self, seat: Seat, decision: DecisionId) -> Result<(), SessionError> {
        let data = json!({ "seat": seat.get(), "decision": decision.seq });
        let budget = self.budget;
        self.with("delegate", data, decision.session, |game| {
            game.delegate_as(seat, decision, budget)
        })
    }

    /// [`Sessions::set_stops`] from the human at `seat`: its own stops, which change no other
    /// seat's.
    pub fn set_stops_as(
        &self,
        seat: Seat,
        session: SessionId,
        stops: StopsSetting,
    ) -> Result<(), SessionError> {
        let data = json!({ "seat": seat.get(), "stops": stops });
        self.with("set_stops", data, session, |game| {
            game.set_stops_as(seat, stops)
        })
    }

    /// [`Sessions::concede`] from the human at `seat`. In a game of more than two the game
    /// goes on without that seat, and a game of two ends.
    pub fn concede_as(&self, seat: Seat, session: SessionId) -> Result<(), SessionError> {
        let data = json!({ "seat": seat.get(), "session": session.0 });
        self.with("concede", data, session, |game| game.concede_as(seat))
    }

    /// [`Sessions::propose`] from the human at `seat`.
    ///
    /// # Errors
    ///
    /// As [`Sessions::propose`].
    pub fn propose_as(&self, seat: Seat, request: ProposeRequest) -> Result<(), SessionError> {
        let mut data = proposal_data(&request);
        data["seat"] = seat.get().into();
        self.with("propose", data, request.decision.session, |game| {
            game.propose_as(seat, request)
        })
    }

    /// Puts the champion agent, at the default effort, on the human seat `seat` of game
    /// `session` from that seat's next decision: its open decision, if one is open, or the
    /// next it is asked. The seat's views go on, and its human may concede or take it back
    /// ([`Sessions::take_back`]). The replay records it.
    pub fn hand_to_agent(&self, seat: Seat, session: SessionId) -> Result<(), SessionError> {
        let data = json!({ "seat": seat.get() });
        self.with("hand_to_agent", data, session, |game| {
            game.hand_to_agent(seat)
        })
    }

    /// Gives the human seat `seat` of game `session`, handed to the agent
    /// ([`Sessions::hand_to_agent`]), back to its human from its next decision. The replay
    /// records it.
    pub fn take_back(&self, seat: Seat, session: SessionId) -> Result<(), SessionError> {
        let data = json!({ "seat": seat.get() });
        self.with("take_back", data, session, |game| game.take_back(seat))
    }

    /// Runs the human's `command` on game `session`, journaling it with `data` and how it
    /// went: a refused command is how a UI out of step with the game shows itself, though
    /// most are a double click, so they go to the journal without a warning.
    pub(super) fn with<R>(
        &self,
        command: &str,
        mut data: serde_json::Value,
        session: SessionId,
        f: impl FnOnce(&GameSession) -> Result<R, SessionError>,
    ) -> Result<R, SessionError> {
        let result = match &*self.lock() {
            Current {
                game: Some((current, game)),
                ..
            } if *current == session => f(game),
            Current {
                forgotten: Some(forgotten),
                ..
            } if *forgotten == session => Err(SessionError::Ended),
            _ => Err(SessionError::StaleSession { session }),
        };
        data["session"] = json!(session.0);
        match &result {
            Ok(_) => journal::debug("command", command, data),
            Err(e) => {
                data["error"] = json!(e);
                journal::info("command", format!("{command} refused: {e}"), data);
            }
        }
        result
    }
}
