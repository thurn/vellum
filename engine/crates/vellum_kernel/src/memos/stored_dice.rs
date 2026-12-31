//! The results of die rolls stored on a permanent
//! ([`vellum_card::ChoiceEffect::StoreRollResults`]).
//!
//! Implements: CR 706.8a
//!
//! Each result is a memo of its own ([`Memo::StoredDie`]), and its place among those of its
//! permanent says which die it is, since two dice of one kind may show the same number. A reroll
//! puts the new result in the place of the old one, so every other die keeps its place. As
//! with every memo, control changes and lost abilities leave them alone, a copy has none, and they
//! end as the permanent leaves (see [CR 400.7]): "An object that moves from one zone to another
//! becomes a new object with no memory of, or relation to, its previous existence."
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007

use super::kinds::Kinds;
use super::{Layout, Memo};
use crate::fixed::Full;
use crate::layout::{Number as _, Queue as _};
use crate::state::State;

impl<L: Layout> State<L> {
    /// The results stored on the permanent in `slot`, by place: the faces of each die and its value
    /// ([CR 706.8a]): "To store the result of a die roll on a permanent means to note both the kind
    /// of die rolled and the result of that roll."
    ///
    /// [CR 706.8a]: https://yawgatog.com/resources/magic-rules/#R7068a
    pub fn stored_dice(&self, slot: L::Slot) -> Vec<(u8, i64)> {
        (self.memos.of(Kinds::CHOSEN).iter())
            .filter(|entry| entry.slot == slot)
            .filter_map(|entry| {
                if let Memo::StoredDie(sides, value) = entry.memo {
                    Some((sides, value.to_i64()))
                } else {
                    None
                }
            })
            .collect()
    }

    /// The greatest number of results stored on the permanent in `slot` that have one value,
    /// whatever the kinds of their dice ([`vellum_card::Amount::LargestStoredResultGroup`]).
    #[cold]
    #[inline(never)]
    pub fn largest_stored_group(&self, slot: L::Slot) -> usize {
        let stored = self.stored_dice(slot);
        (stored.iter())
            .map(|(_, value)| stored.iter().filter(|(_, other)| other == value).count())
            .max()
            .unwrap_or(0)
    }

    /// Stores the result `value` of a die with `sides` faces on the permanent in `slot`, after those
    /// already there. The layers read it, so their results are then stale.
    ///
    /// # Errors
    ///
    /// If the memo store has no room, or a value this large does not fit.
    #[cold]
    #[inline(never)]
    pub fn store_die(&mut self, slot: L::Slot, sides: u8, value: i64) -> Result<(), Full> {
        let value = L::Pt::try_from_i64(value).ok_or_else(Full::here)?;
        self.remember(slot, Memo::StoredDie(sides, value))
    }

    /// Puts `value` in `place` of the results stored on the permanent in `slot`, in the place of the
    /// one a reroll took away. The die keeps its kind.
    ///
    /// # Errors
    ///
    /// If a value this large does not fit.
    #[cold]
    #[inline(never)]
    pub fn replace_stored_die(
        &mut self,
        slot: L::Slot,
        place: usize,
        value: i64,
    ) -> Result<(), Full> {
        let value = L::Pt::try_from_i64(value).ok_or_else(Full::here)?;
        let stored = (self.memos.entries.as_mut_slice().iter_mut())
            .filter(|entry| entry.slot == slot)
            .filter_map(|entry| {
                if let Memo::StoredDie(_, old) = &mut entry.memo {
                    Some(old)
                } else {
                    None
                }
            })
            .nth(place);
        if let Some(old) = stored {
            *old = value;
            self.flags.derived_dirty = true;
        }
        Ok(())
    }
}
