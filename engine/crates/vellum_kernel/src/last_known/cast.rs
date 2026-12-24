//! Whether a permanent that left the battlefield was cast.
//!
//! Implements: none. Keeps what "if you cast it" asks of a source that has left.

use super::{KnownFlags, LastKnown};
use crate::layout::Layout;

impl KnownFlags {
    /// It was a spell its controller cast ([`crate::State::was_cast`]). The bit above the three
    /// that say who else put a lore counter on it.
    pub(super) const CAST: KnownFlags = KnownFlags(1 << 7);
}

impl<L: Layout> LastKnown<L> {
    /// Whether it was a spell its controller cast, which became it as it resolved.
    #[inline]
    pub fn was_cast(&self) -> bool {
        self.flags.contains(KnownFlags::CAST)
    }

    /// Whether it was a spell that was cast in the turn it left. A spell never stays on the
    /// stack into another turn, so one that entered this turn was cast this turn.
    #[inline]
    pub fn cast_this_turn(&self) -> bool {
        self.was_cast() && self.entered_this_turn()
    }
}
