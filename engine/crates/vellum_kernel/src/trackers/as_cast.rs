//! What a spell's own ability asks of the game as the spell was cast
//! ([`Condition::AsCast`]): the conditions a game's table numbers for each face, and the
//! answers the spell remembers ([`Memo::HeldAsCast`]).
//!
//! Implements: none. Stores the answers for the spell's effect to read as it resolves.

use vellum_card::{Condition, FaceIx};

use crate::fixed::Full;
use crate::ids::CardId as _;
use crate::layout::Layout;
use crate::memos::Memo;
use crate::state::State;
use crate::table::GameTable;

/// How many such conditions one face may ask, a bit of the memo each.
pub(crate) const AS_CAST_CONDITIONS: usize = u8::BITS as usize;

/// A condition that a face asks of the game as a spell cast as that face becomes cast.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AsCast {
    /// The index of the card's definition in the game's table.
    pub(crate) card: usize,
    pub(crate) face: FaceIx,
    pub(crate) condition: &'static Condition,
}

impl GameTable {
    /// The conditions `face` of `card` asks of the game as its spell becomes cast, each with its
    /// bit in [`Memo::HeldAsCast`].
    pub fn asked_as_cast<L: Layout>(
        &self,
        card: L::Card,
        face: FaceIx,
    ) -> impl Iterator<Item = (u8, &'static Condition)> {
        (self.tallies().as_cast.iter())
            .filter(move |asked| asked.card == card.index() && asked.face == face)
            .enumerate()
            .map(|(bit, asked)| (1 << bit, asked.condition))
    }
}

impl<L: Layout> State<L> {
    /// Has the spell in `slot`, which has just become cast, remember which of the conditions its
    /// face asks held, as the bits of [`GameTable::asked_as_cast`]. A spell for which none held
    /// remembers nothing.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    pub fn remember_held_as_cast(&mut self, slot: L::Slot, held: u8) -> Result<(), Full> {
        if held == 0 {
            return Ok(());
        }
        self.remember(slot, Memo::HeldAsCast(held))
    }

    /// Whether `condition` held as the spell in `slot`, a spell cast as `face` of `card`, became
    /// cast. Never of a copy, which was not cast (see CR 707.10).
    pub fn held_as_cast(
        &self,
        t: &GameTable,
        slot: L::Slot,
        card: L::Card,
        face: FaceIx,
        condition: &Condition,
    ) -> bool {
        let held = self.conditions_held_as_cast(slot);
        held != 0
            && t.asked_as_cast::<L>(card, face)
                .any(|(bit, asked)| held & bit != 0 && asked == condition)
    }
}
