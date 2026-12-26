//! The starting loyalty that a copy exception sets.
//!
//! Implements: none. Reads the exception for the rule that puts loyalty counters on a permanent.

use vellum_card::CopyChange;

use super::Copiable;
use crate::layout::Layout;
use crate::table::GameTable;

impl<L: Layout> Copiable<L> {
    /// Whether an exception of these values says that the starting loyalty is the X their object
    /// remembers ([`CopyChange::StartingLoyaltyOfSacrificed`]), and not the number printed on the
    /// face. Values with no exception answer after one test.
    #[inline]
    #[must_use]
    pub fn starts_with_loyalty_x(self, t: &GameTable) -> bool {
        self.loyalty_exception(t) == Some(CopyChange::StartingLoyaltyOfSacrificed)
    }

    /// The last copy effect to set loyalty wins (see [CR 707.9b]): "The final set of values
    /// for that characteristic becomes part of the copiable values of the copy."
    ///
    /// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
    fn loyalty_exception(&self, t: &GameTable) -> Option<CopyChange> {
        if !self.is_excepted() {
            return None;
        }
        self.additions()
            .flat_map(|a| a.changes(t))
            .copied()
            .filter(|c| {
                matches!(
                    c,
                    CopyChange::StartingLoyalty(_) | CopyChange::StartingLoyaltyOfSacrificed
                )
            })
            .last()
    }

    /// The starting loyalty of the copy before entry replacements modify its counters.
    pub fn starting_loyalty(self, t: &GameTable, printed: u8, x: L::Count) -> L::Count {
        match self.loyalty_exception(t) {
            Some(CopyChange::StartingLoyalty(n)) => n.into(),
            Some(CopyChange::StartingLoyaltyOfSacrificed) => x,
            _ => printed.into(),
        }
    }
}
