//! The part of a game's setup that a draft before it decides.
//!
//! Implements: none. It holds what a draft noted, which no rule changes in a game.

use vellum_card::{Colors, DraftNotes};

use super::GameTable;
use crate::ids::Seat;

impl GameTable {
    /// The colors chosen as `seat` drafted the cards that note colors
    /// (`vellum_card::Drafting::RevealAndChooseColors`), which
    /// `vellum_card::Filter::ColorNotedInDraft` reads: none unless the setup notes some.
    pub fn noted_draft_colors(&self, seat: Seat) -> Colors {
        self.draft_colors[seat.index()]
    }

    /// Records the colors chosen as `seat` drafted, before the game begins.
    pub fn note_draft_colors(&mut self, seat: Seat, colors: Colors) {
        self.draft_colors[seat.index()] = colors;
    }

    /// What `seat` noted while drafting besides colors, which
    /// `vellum_card::Filter::NameNotedInDraft`, `Amount::RemovedFromDraft`,
    /// `Amount::HighestNotedInDraft` and `Players::NotedInDraft` read: nothing unless the
    /// setup notes some.
    pub fn draft_notes(&self, seat: Seat) -> DraftNotes {
        self.draft_notes[seat.index()]
    }

    /// Records what `seat` noted as they drafted, before the game begins.
    pub fn note_draft(&mut self, seat: Seat, notes: DraftNotes) {
        self.draft_notes[seat.index()] = notes;
    }
}
