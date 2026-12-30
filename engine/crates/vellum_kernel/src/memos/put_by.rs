//! Who put each permanent onto the battlefield, where that is not the player it entered under
//! the control of.
//!
//! Implements: none. Keeps a fact about a permanent for triggered abilities to read.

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
}
