//! The shortcuts the sessions' games may offer ([`Sessions::with_shortcuts`]), the command
//! that proposes one ([`Sessions::shortcut`]), and the commands that answer a proposal
//! ([`Sessions::respond_shortcut`]) or take one back ([`Sessions::cancel_proposal`]).

use serde_json::json;
use vellum_card::ShortcutDef;
use vellum_engine::Seat;

use super::Sessions;
use crate::SessionError;
use crate::ipc::{CancelProposalRequest, RespondRequest};
use crate::protocol::DecisionId;
use crate::session::GameSession;

impl Sessions {
    /// Lets games started or resumed from now on offer the shortcuts of `shortcuts`
    /// (`vellum_cards::SHORTCUTS`). Each game keeps only those whose every piece card is in some
    /// decklist of the game. Sessions without it offer none.
    #[must_use]
    pub fn with_shortcuts(mut self, shortcuts: &'static [&'static ShortcutDef]) -> Self {
        self.shortcuts = shortcuts;
        self
    }

    /// Starts the shortcut `offer` of the human's open decision `decision`
    /// ([`crate::protocol::ShortcutOffer::offer`]), for `count` iterations if the offer lets the
    /// human choose how many.
    ///
    /// # Errors
    ///
    /// [`SessionError::NoShortcut`] when the open decision offers no such shortcut.
    pub fn shortcut(
        &self,
        decision: DecisionId,
        offer: u16,
        count: u32,
    ) -> Result<(), SessionError> {
        let data = json!({ "decision": decision.seq, "offer": offer, "count": count });
        self.with("shortcut", data, decision.session, |game| {
            game.shortcut(decision, offer, count)
        })
    }

    /// Answers the shortcut proposal `request` names for the human
    /// ([`crate::protocol::Status::Proposed`]).
    ///
    /// # Errors
    ///
    /// [`SessionError::NoProposal`] when no proposal of that number waits for the human's
    /// answer, as none does until games hold proposals open.
    pub fn respond_shortcut(&self, request: RespondRequest) -> Result<(), SessionError> {
        self.on_proposal("respond_shortcut", request.proposal, |game| {
            game.respond_shortcut(request)
        })
    }

    /// [`Sessions::respond_shortcut`] from the human at `seat`.
    ///
    /// # Errors
    ///
    /// As [`Sessions::respond_shortcut`], and [`SessionError::NotHuman`] for a seat no human
    /// plays.
    pub fn respond_shortcut_as(
        &self,
        seat: Seat,
        request: RespondRequest,
    ) -> Result<(), SessionError> {
        self.on_proposal("respond_shortcut", request.proposal, |game| {
            game.respond_shortcut_as(seat, request)
        })
    }

    /// Takes back the shortcut the human proposed, which `request` names, while the other
    /// players answer it ([`crate::protocol::Status::AwaitingResponses`]).
    ///
    /// # Errors
    ///
    /// [`SessionError::NoProposal`] when the human has no such proposal waiting, as none does
    /// until games hold proposals open.
    pub fn cancel_proposal(&self, request: CancelProposalRequest) -> Result<(), SessionError> {
        self.on_proposal("cancel_proposal", request.proposal, |game| {
            game.cancel_proposal(request)
        })
    }

    /// [`Sessions::cancel_proposal`] from the human at `seat`.
    ///
    /// # Errors
    ///
    /// As [`Sessions::cancel_proposal`], and [`SessionError::NotHuman`] for a seat no human
    /// plays.
    pub fn cancel_proposal_as(
        &self,
        seat: Seat,
        request: CancelProposalRequest,
    ) -> Result<(), SessionError> {
        self.on_proposal("cancel_proposal", request.proposal, |game| {
            game.cancel_proposal_as(seat, request)
        })
    }

    /// Runs `f`, the command `command` about shortcut proposal `proposal`, on the game in
    /// progress. A proposal's request names no game, since a proposal is open only in the
    /// game in progress, so with none in progress there is no such proposal.
    fn on_proposal(
        &self,
        command: &str,
        proposal: u32,
        f: impl FnOnce(&GameSession) -> Result<(), SessionError>,
    ) -> Result<(), SessionError> {
        let current = self.lock().game.as_ref().map(|(session, _)| *session);
        let Some(session) = current else {
            return Err(SessionError::NoProposal { proposal });
        };
        self.with(command, json!({ "proposal": proposal }), session, f)
    }
}
