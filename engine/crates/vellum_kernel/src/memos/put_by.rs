//! Who put each permanent onto the battlefield, where that is not the player it entered under
//! the control of, and who cast its spell.
//!
//! Implements: none. Keeps a fact about a permanent for triggered abilities to read.

use super::spell::taken_from;
use super::{Kinds, Memo};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;

impl<L: Layout> State<L> {
    /// Notes that `player` put the permanent that just entered in `slot` onto the battlefield.
    /// Nothing is kept for the player it entered under the control of (see CR 110.2a).
    pub fn note_put_onto_battlefield_by(
        &mut self,
        slot: L::Slot,
        player: Seat,
    ) -> Result<(), Full> {
        if player == self.object(slot).base_controller {
            return Ok(());
        }
        self.remember(slot, Memo::PutOntoBattlefieldBy(player))
    }

    /// The player who put the permanent in `slot` onto the battlefield, in a game that notes it
    /// ([`crate::Capability::NotesPutters`]).
    pub fn put_onto_battlefield_by(&self, slot: L::Slot) -> Seat {
        let noted = self.memos.find(Kinds::CONTROLLED_BY, slot, |memo| {
            if let Memo::PutOntoBattlefieldBy(player) = memo {
                Some(player)
            } else {
                None
            }
        });
        noted.unwrap_or_else(|| self.object(slot).base_controller)
    }

    /// Has the permanent that just entered in `slot` remember that `caster` cast its spell, and
    /// which counted filters accepted the spell as it became cast (`cast_filters`).
    /// "If you cast it" asks about the player it entered under the control of ([`Memo::Cast`]),
    /// who did not cast it where they took the spell or a replacement effect gave them the
    /// permanent ([`Memo::SpellTakenFrom`]).
    pub fn remember_caster(
        &mut self,
        slot: L::Slot,
        caster: Seat,
        cast_filters: u8,
    ) -> Result<(), Full> {
        let memo = if caster == self.object(slot).base_controller {
            Memo::Cast(cast_filters)
        } else {
            Memo::SpellTakenFrom(caster)
        };
        self.remember(slot, memo)
    }

    /// The player who cast the spell that became the permanent in `slot`. None for one that was
    /// not cast, and a game asks only with [`crate::Capability::RemembersCast`].
    #[cold]
    pub fn caster_of_permanent(&self, slot: L::Slot) -> Option<Seat> {
        if self.was_cast(slot) {
            return Some(self.object(slot).base_controller);
        }
        self.memos.find(Kinds::CONTROLLED_BY, slot, taken_from)
    }
}
