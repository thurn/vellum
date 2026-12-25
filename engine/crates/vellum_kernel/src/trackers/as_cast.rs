//! What a spell's own ability asks of the game as the spell was cast ([`Condition::AsCast`],
//! [`Amount::AsCast`]): the questions a game's table numbers for each face, and the answers the
//! spell remembers ([`Memo::HeldAsCast`], [`Memo::AmountAsCast`]).
//!
//! Implements: none. Stores the answers for the spell's effect to read as it resolves.

use vellum_card::{Amount, Condition, FaceIx};

use crate::fixed::Full;
use crate::ids::CardId as _;
use crate::layout::{Layout, Number as _};
use crate::memos::Memo;
use crate::state::State;
use crate::table::GameTable;

/// How many such questions one face may ask, a bit of [`Memo::HeldAsCast`] each.
pub(crate) const AS_CAST_QUESTIONS: usize = u8::BITS as usize;

/// What a spell's ability asks "as you cast this spell".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AskedAsCast {
    /// Whether this held ([`Condition::AsCast`]).
    Held(&'static Condition),
    /// How much this was ([`Amount::AsCast`]).
    Amount(&'static Amount),
}

/// A question that a face asks of the game as a spell cast as that face becomes cast.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AsCast {
    /// The index of the card's definition in the game's table.
    pub(crate) card: usize,
    pub(crate) face: FaceIx,
    pub(crate) question: AskedAsCast,
}

impl GameTable {
    /// The questions `face` of `card` asks of the game as its spell becomes cast, each with its
    /// bit in [`Memo::HeldAsCast`], which also names an amount's [`Memo::AmountAsCast`].
    pub fn asked_as_cast<L: Layout>(
        &self,
        card: L::Card,
        face: FaceIx,
    ) -> impl Iterator<Item = (u8, AskedAsCast)> {
        (self.tallies().as_cast.iter())
            .filter(move |asked| asked.card == card.index() && asked.face == face)
            .enumerate()
            .map(|(bit, asked)| (1 << bit, asked.question))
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
            && t.asked_as_cast::<L>(card, face).any(|(bit, asked)| {
                held & bit != 0 && matches!(asked, AskedAsCast::Held(c) if c == condition)
            })
    }

    /// Has the spell in `slot`, which has just become cast, remember that the amount its face
    /// asks for with the bit `asked` of [`GameTable::asked_as_cast`] was `amount`. A spell for
    /// which it was 0 remembers nothing.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    pub fn remember_amount_as_cast(
        &mut self,
        slot: L::Slot,
        asked: u8,
        amount: L::Count,
    ) -> Result<(), Full> {
        if amount.is_zero() {
            return Ok(());
        }
        self.remember(slot, Memo::AmountAsCast(asked, amount))
    }

    /// How much `amount` was as the spell in `slot`, a spell cast as `face` of `card`, became
    /// cast: 0 for a copy, which was not cast (see CR 707.10).
    pub fn amount_as_cast(
        &self,
        t: &GameTable,
        slot: L::Slot,
        card: L::Card,
        face: FaceIx,
        amount: &Amount,
    ) -> L::Count {
        t.asked_as_cast::<L>(card, face)
            .find(|&(_, asked)| matches!(asked, AskedAsCast::Amount(a) if a == amount))
            .map_or(L::Count::ZERO, |(bit, _)| self.counted_as_cast(slot, bit))
    }
}
