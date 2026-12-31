//! The part of a game's setup that a draft before it decides.
//!
//! Implements: none. It holds what a draft noted, which no rule changes in a game.

use vellum_card::{DraftNotes, FaceIx, Keywords, Types};

use super::{CardTable, GameTable, TableError};
use crate::ids::Seat;
use crate::subtypes::GameSubtypes;

impl GameTable {
    /// What `seat` noted while drafting cards named `card`, which the filters, amounts, players,
    /// condition and mana that name `card` read: nothing unless the setup notes some.
    pub fn draft_notes(&self, seat: Seat, card: &str) -> &'static DraftNotes {
        (self.draft_notes[seat.index()].iter())
            .find(|notes| notes.card == card)
            .unwrap_or(&DraftNotes::NONE)
    }

    /// Whether the setup notes anything that `seat` did while drafting, a record that says nothing
    /// more included: then `seat` drafted, and the cards of their pool that are not in their deck
    /// are their sideboard (see CR 905.1d).
    pub fn has_draft_notes(&self, seat: Seat) -> bool {
        !self.draft_notes[seat.index()].is_empty()
    }

    /// Records what `seat` noted as they drafted, one of `notes` for each card name, before the
    /// game begins. It replaces what was recorded for `seat`. `cards` has the cards removed from
    /// the draft, which are in no deck, so the game has no other record of them.
    ///
    /// # Errors
    ///
    /// A card removed from the draft that `cards` lacks, or more subtypes than a state numbers
    /// once the noted creature types join those of the game's cards.
    pub fn note_draft(
        &mut self,
        seat: Seat,
        notes: &'static [DraftNotes],
        cards: &CardTable,
    ) -> Result<(), TableError> {
        self.removed_draft_keywords.retain(|&(of, ..)| of != seat);
        for noted in notes {
            let mut keywords = Keywords::NONE;
            for &name in noted.removed_face_up {
                let card = cards.get(name).ok_or(TableError::UnknownCard(name))?;
                // Outside the game a card has only the characteristics of its front face (see
                // CR 712.8a).
                let front = card.face(FaceIx::FRONT);
                if front.types.intersects(Types::CREATURE) {
                    keywords = keywords.union(front.keywords);
                }
            }
            if keywords != Keywords::NONE {
                (self.removed_draft_keywords).push((seat, noted.card, keywords));
            }
            // A creature can be made a noted type that no card of the game names.
            (self.subtypes.number_also(noted.creature_types))
                .map_err(|count| TableError::Subtypes { count })?;
        }
        self.draft_notes[seat.index()] = notes;
        Ok(())
    }

    /// The keywords printed on the creature cards that `seat` removed from the draft with cards
    /// named `card` (`vellum_card::LentFrom::RemovedFromDraft`): none unless the setup notes some.
    pub fn removed_draft_keywords(&self, seat: Seat, card: &str) -> Keywords {
        (self.removed_draft_keywords.iter())
            .find(|&&(of, name, _)| of == seat && name == card)
            .map_or(Keywords::NONE, |&(.., keywords)| keywords)
    }

    /// Whether `subtypes`, which an object has now, has a creature type that `seat` noted while
    /// drafting cards named `card` (`vellum_card::Filter::CreatureTypeNotedInDraft`).
    pub fn noted_draft_type(&self, seat: Seat, card: &str, subtypes: GameSubtypes) -> bool {
        (self.draft_notes(seat, card).creature_types.iter())
            .any(|&noted| subtypes.contains(self.subtypes(), noted))
    }
}
