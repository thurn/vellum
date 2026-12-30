//! The part of a game's setup that a draft before it decides.
//!
//! Implements: none. It holds what a draft noted, which no rule changes in a game.

use vellum_card::{Colors, DraftNotes, FaceIx, Keywords, Types};

use super::{CardTable, GameTable};
use crate::ids::Seat;
use crate::subtypes::GameSubtypes;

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
    /// `Amount::HighestNotedInDraft`, `Condition::GuessedInDraft` and `Players::NotedInDraft` read: nothing unless the
    /// setup notes some.
    pub fn draft_notes(&self, seat: Seat) -> DraftNotes {
        self.draft_notes[seat.index()]
    }

    /// Records what `seat` noted as they drafted, before the game begins. `cards` has the cards
    /// removed from the draft, which are in no deck, so the game has no other record of them.
    ///
    /// # Errors
    ///
    /// The name of a card removed from the draft that `cards` lacks.
    pub fn note_draft(
        &mut self,
        seat: Seat,
        notes: DraftNotes,
        cards: &CardTable,
    ) -> Result<(), &'static str> {
        let mut keywords = Keywords::NONE;
        for &name in notes.removed_face_up {
            let card = cards.get(name).ok_or(name)?;
            // Outside the game a card has only the characteristics of its front face (see CR
            // 712.8a).
            let front = card.face(FaceIx::FRONT);
            if front.types.intersects(Types::CREATURE) {
                keywords = keywords.union(front.keywords);
            }
        }
        self.draft_notes[seat.index()] = notes;
        self.removed_draft_keywords[seat.index()] = keywords;
        Ok(())
    }

    /// The keywords printed on the creature cards that `seat` removed from the draft
    /// (`vellum_card::LentFrom::RemovedFromDraft`): none unless the setup notes some.
    pub fn removed_draft_keywords(&self, seat: Seat) -> Keywords {
        self.removed_draft_keywords[seat.index()]
    }

    /// Whether `subtypes`, which an object has now, has a creature type that `seat` noted while
    /// drafting (`vellum_card::Filter::CreatureTypeNotedInDraft`).
    pub fn noted_draft_type(&self, seat: Seat, subtypes: GameSubtypes) -> bool {
        (self.draft_notes(seat).creature_types.iter())
            .any(|&noted| subtypes.contains(self.subtypes(), noted))
    }
}
