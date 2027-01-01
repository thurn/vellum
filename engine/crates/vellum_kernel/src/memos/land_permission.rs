//! Which permanent's permission the land being played from a graveyard uses, from when its player
//! chooses it until the land enters.
//! Implements: none. Stores a choice the rules make (see CR 601.3).

use super::{Full, Kinds, Layout, Memo, State};

impl<L: Layout> State<L> {
    /// The number in [`Memo::CastFromGraveyard`] that stands for the permission chosen for the land
    /// being played, in place of a card type's.
    const FOR_LAND_BEING_PLAYED: u8 = u8::MAX;

    /// Records that the player of the land being played from a graveyard chose the permission of the
    /// permanent in `slot` for it. The land may ask other questions before it enters and uses the
    /// permission ([`State::take_land_permission`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn choose_land_permission(&mut self, slot: L::Slot) -> Result<(), Full> {
        let chosen = Memo::CastFromGraveyard(Some(Self::FOR_LAND_BEING_PLAYED));
        self.remember(slot, chosen)
    }

    /// The permanent whose permission was chosen for the land being played
    /// ([`State::choose_land_permission`]), which then no longer is.
    #[cold]
    #[inline(never)]
    pub fn take_land_permission(&mut self) -> Option<L::Slot> {
        let chosen = Memo::CastFromGraveyard(Some(Self::FOR_LAND_BEING_PLAYED));
        let of_turn = self.memos.of(Kinds::USED_THIS_TURN).iter();
        let slot = of_turn
            .filter(|e| e.memo == chosen)
            .map(|e| e.slot)
            .next()?;
        let done = self.memos.end(|e| e.memo != chosen);
        self.settle_ended(done);
        Some(slot)
    }
}
