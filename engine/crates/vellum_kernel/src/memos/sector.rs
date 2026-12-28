//! The sectors of the battlefield that creatures are assigned to while something has space
//! sculptor (see [CR 702.158]).
//!
//! Implements: none. Keeps the designations that the state-based action gives and ends.
//!
//! [CR 702.158]: https://yawgatog.com/resources/magic-rules/#R702158

use vellum_card::Sector;

use super::{Kinds, Memo};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::State;

impl<L: Layout> State<L> {
    /// The sector that the permanent in this slot was assigned to, if any (see [CR 702.158e]):
    /// "Two permanents are in the same sector if each has the same sector designation." While no
    /// permanent has a designation this costs one AND.
    ///
    /// [CR 702.158e]: https://yawgatog.com/resources/magic-rules/#R702158e
    #[inline]
    pub fn sector_of(&self, slot: L::Slot) -> Option<Sector> {
        self.memos.find(Kinds::SOLVED, slot, |memo| {
            if let Memo::Sector(sector) = memo {
                Some(sector)
            } else {
                None
            }
        })
    }

    /// Whether any permanent has a sector designation.
    #[inline]
    pub fn has_sectors(&self) -> bool {
        (self.memos.of(Kinds::SOLVED).iter()).any(|e| matches!(e.memo, Memo::Sector(_)))
    }

    /// Assigns the creature in this slot, which must have no sector yet, to `sector`.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn assign_sector(&mut self, slot: L::Slot, sector: Sector) -> Result<(), Full> {
        debug_assert!(self.sector_of(slot).is_none());
        self.remember(slot, Memo::Sector(sector))
    }

    /// Ends every sector designation, once nothing with space sculptor is left (see
    /// CR 702.158b).
    #[cold]
    #[inline(never)]
    pub fn forget_sectors(&mut self) {
        let done = self.memos.end(|e| !matches!(e.memo, Memo::Sector(_)));
        self.settle_ended(done);
    }
}
