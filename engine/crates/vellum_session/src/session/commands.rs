//! The commands a human sends a game in progress: each is checked against the open decision
//! of the seat it comes from, here on the sender's thread, before the game takes it. Each
//! command without a seat acts for the local human's seat.

use std::sync::PoisonError;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;

use vellum_engine::Seat;
use vellum_search::Budget;

use super::{Command, GameSession};
use crate::SessionError;
use crate::game::OpenDecision;
use crate::ipc::{CancelProposalRequest, ChooseRequest, ProposeRequest, RespondRequest};
use crate::prompt::{ClickReply, ClickRequest};
use crate::protocol::{DecisionId, StopsSetting};

impl GameSession {
    /// The open decision, if any, once checked that `seat` decides it.
    fn open_for(&self, seat: Seat) -> Result<OpenDecision, SessionError> {
        let open = *self.open.lock().unwrap_or_else(PoisonError::into_inner);
        open.ok_or(SessionError::NotDeciding)?.by(seat)
    }

    /// Checks `check` against the open decision of `seat` and closes it, so that no second
    /// command acts on it.
    fn close_for<R>(
        &self,
        seat: Seat,
        check: impl FnOnce(OpenDecision) -> Result<R, SessionError>,
    ) -> Result<R, SessionError> {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let checked = check(open.ok_or(SessionError::NotDeciding)?.by(seat)?)?;
        *open = None;
        Ok(checked)
    }

    /// [`GameSession::choose_as`] the local human.
    pub(crate) fn choose(&self, request: ChooseRequest) -> Result<(), SessionError> {
        self.choose_as(self.local, request)
    }

    /// Answers `seat`'s open decision `id` with its candidate `index`. On its own thread the
    /// game takes it later; the next view arrives through `emit`.
    pub(crate) fn choose_as(&self, seat: Seat, request: ChooseRequest) -> Result<(), SessionError> {
        let answer = self.close_for(seat, |open| open.answer(request.decision, request.index))?;
        let answer = if request.continuation == Some(true) {
            answer.as_continuation()
        } else {
            answer
        };
        self.send(Command::Choose(answer))
    }

    /// [`GameSession::send_click_as`] the local human.
    pub(crate) fn send_click(
        &self,
        request: ClickRequest,
        reply: Sender<Result<ClickReply, SessionError>>,
    ) -> Result<(), SessionError> {
        self.send_click_as(self.local, request, reply)
    }

    /// Checks and sends `seat`'s click while the caller still holds the current session lock.
    pub(crate) fn send_click_as(
        &self,
        seat: Seat,
        request: ClickRequest,
        reply: Sender<Result<ClickReply, SessionError>>,
    ) -> Result<(), SessionError> {
        self.open_for(seat)?
            .answer(request.decision, crate::CandidateIndex(0))?;
        self.send(Command::Click(request, reply))
    }

    /// [`GameSession::cancel_as`] the local human.
    pub(crate) fn cancel(&self, id: DecisionId) -> Result<(), SessionError> {
        self.cancel_as(self.local, id)
    }

    /// Takes back the cast `seat`'s open decision `id` is part of ([`Game::cancel`]). The
    /// view of their priority again arrives through `emit`.
    pub(crate) fn cancel_as(&self, seat: Seat, id: DecisionId) -> Result<(), SessionError> {
        self.close_for(seat, |open| open.cancel(id))?;
        self.send(Command::Cancel)
    }

    /// [`GameSession::undo_as`] the local human.
    pub(crate) fn undo(&self, id: DecisionId) -> Result<(), SessionError> {
        self.undo_as(self.local, id)
    }

    /// Takes back `seat`'s latest answer from their open decision `id` ([`Game::undo`]). The
    /// view of the decision it answered arrives through `emit`.
    pub(crate) fn undo_as(&self, seat: Seat, id: DecisionId) -> Result<(), SessionError> {
        self.close_for(seat, |open| open.undo(id))?;
        self.send(Command::Undo)
    }

    /// [`GameSession::propose_as`] the local human.
    pub(crate) fn propose(&self, request: ProposeRequest) -> Result<(), SessionError> {
        self.propose_as(self.local, request)
    }

    /// Proposes, for `seat`, the shortcut `request` names at their open decision
    /// ([`Game::propose`]). The views of the run arrive through `emit`.
    pub(crate) fn propose_as(
        &self,
        seat: Seat,
        request: ProposeRequest,
    ) -> Result<(), SessionError> {
        self.close_for(seat, |open| open.shortcut(request.decision, request.offer))?;
        self.send(Command::Propose(request))
    }

    /// [`GameSession::respond_shortcut_as`] the local human.
    pub(crate) fn respond_shortcut(&self, request: RespondRequest) -> Result<(), SessionError> {
        self.respond_shortcut_as(self.local, request)
    }

    /// Answers, for `seat`, the shortcut another player proposed ([`Game::respond_shortcut`]),
    /// as [CR 733.2b] lets them: "Each other player, in turn order starting after the player who suggested
    /// the shortcut, may either accept the proposed sequence, or shorten it by naming a place
    /// where they will make a game choice that's different than what's been proposed." The
    /// next view, of the next player asked or of the run, arrives through `emit`.
    ///
    /// [CR 733.2b]: https://yawgatog.com/resources/magic-rules/#R7332b
    pub(crate) fn respond_shortcut_as(
        &self,
        seat: Seat,
        request: RespondRequest,
    ) -> Result<(), SessionError> {
        let proposal = request.proposal;
        self.on_proposal(seat, proposal, |open| open.respond(seat, proposal))?;
        self.send(Command::Respond(seat, request.response))
    }

    /// [`GameSession::cancel_proposal_as`] the local human.
    pub(crate) fn cancel_proposal(
        &self,
        request: CancelProposalRequest,
    ) -> Result<(), SessionError> {
        self.cancel_proposal_as(self.local, request)
    }

    /// Takes back, for `seat`, the shortcut they proposed while the other players answer it
    /// ([`Game::cancel_proposal`]). The view of their priority again arrives through `emit`.
    pub(crate) fn cancel_proposal_as(
        &self,
        seat: Seat,
        request: CancelProposalRequest,
    ) -> Result<(), SessionError> {
        let proposal = request.proposal;
        self.on_proposal(seat, proposal, |open| open.withdraw(seat, proposal))?;
        self.send(Command::CancelProposal(seat))
    }

    /// Checks `check` against the open shortcut proposal numbered `proposal` and closes it, so
    /// that no second command acts on it: a seat no human plays has no part in one, and with
    /// nothing open there is none.
    fn on_proposal(
        &self,
        seat: Seat,
        proposal: u32,
        check: impl FnOnce(OpenDecision) -> Result<(), SessionError>,
    ) -> Result<(), SessionError> {
        if !self.humans.contains(&seat) {
            return Err(SessionError::NotHuman { seat: seat.get() });
        }
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(decision) = *open else {
            return Err(SessionError::NoProposal { proposal });
        };
        check(decision)?;
        *open = None;
        Ok(())
    }

    /// [`GameSession::pass_on_as`] the local human.
    pub(crate) fn pass_on(&self, id: DecisionId) -> Result<(), SessionError> {
        self.pass_on_as(self.local, id)
    }

    /// Passes on from `seat`'s open decision `id` to their next stop ([`Game::pass_on`]).
    /// The next view arrives through `emit`.
    pub(crate) fn pass_on_as(&self, seat: Seat, id: DecisionId) -> Result<(), SessionError> {
        let answer = self.close_for(seat, |open| open.pass_on(id))?;
        self.send(Command::PassOn(answer))
    }

    /// [`GameSession::delegate_as`] the local human.
    pub(crate) fn delegate(&self, id: DecisionId, budget: Budget) -> Result<(), SessionError> {
        self.delegate_as(self.local, id, budget)
    }

    /// Has an agent searching with `budget` answer `seat`'s open decision `id` for them
    /// ([`Game::delegate`]). The next view arrives through `emit`.
    pub(crate) fn delegate_as(
        &self,
        seat: Seat,
        id: DecisionId,
        budget: Budget,
    ) -> Result<(), SessionError> {
        self.close_for(seat, |open| open.answer(id, crate::CandidateIndex(0)))?;
        self.send(Command::Delegate(budget))
    }

    /// [`GameSession::set_stops_as`] the local human.
    pub(crate) fn set_stops(&self, stops: StopsSetting) -> Result<(), SessionError> {
        self.set_stops_as(self.local, stops)
    }

    /// Changes `seat`'s priority stops ([`Game::set_stops_as`]). It takes effect at their next
    /// decision, or at the open one, whose view is emitted again with the new setting.
    pub(crate) fn set_stops_as(&self, seat: Seat, stops: StopsSetting) -> Result<(), SessionError> {
        self.send(Command::SetStops(seat, stops))
    }

    /// Puts the champion agent on the human seat `seat` from its next decision
    /// ([`Game::hand_to_agent`]), even while the game plays on without asking any human. The
    /// seat's open decision, if one is open, closes: the agent answers it.
    pub(crate) fn hand_to_agent(&self, seat: Seat) -> Result<(), SessionError> {
        self.request_handing(seat, true)
    }

    /// Gives the human seat `seat` back to its human from its next decision
    /// ([`Game::take_back`]), even while the game plays on without asking any human.
    pub(crate) fn take_back(&self, seat: Seat) -> Result<(), SessionError> {
        self.request_handing(seat, false)
    }

    fn request_handing(&self, seat: Seat, hand: bool) -> Result<(), SessionError> {
        if !self.humans.contains(&seat) {
            return Err(SessionError::NotHuman { seat: seat.get() });
        }
        (self.handing.lock().unwrap_or_else(PoisonError::into_inner)).push((seat, hand));
        if hand {
            let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
            if open.is_some_and(|open| open.decider() == Some(seat)) {
                *open = None;
            }
        }
        self.send(Command::Hand)
    }

    /// [`GameSession::concede_as`] the local human.
    pub(crate) fn concede(&self) -> Result<(), SessionError> {
        self.concede_as(self.local)
    }

    /// The human at `seat` concedes ([`Game::concede_as`]). The view of the game's end, or of
    /// the game going on without them, arrives through `emit` at the next decision, a human's
    /// or before an agent's next one.
    pub(crate) fn concede_as(&self, seat: Seat) -> Result<(), SessionError> {
        self.conceded.fetch_or(1 << seat.index(), Ordering::Relaxed);
        *self.open.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.send(Command::Concede)
    }
}
