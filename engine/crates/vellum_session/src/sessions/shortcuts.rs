//! The shortcuts the sessions' games may offer ([`Sessions::with_shortcuts`]), and the
//! command that starts one ([`Sessions::shortcut`]).

use serde_json::json;
use vellum_card::ShortcutDef;

use super::Sessions;
use crate::SessionError;
use crate::protocol::DecisionId;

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
}
