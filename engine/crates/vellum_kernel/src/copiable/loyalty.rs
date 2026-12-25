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
        self.is_excepted()
            && (self.additions())
                .any(|a| (a.changes(t)).contains(&CopyChange::StartingLoyaltyOfSacrificed))
    }
}
