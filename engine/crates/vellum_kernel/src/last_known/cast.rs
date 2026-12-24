//! Whether a permanent that left the battlefield was cast the turn it left.
//!
//! Implements: none. Keeps what protection from permanents that were cast this turn asks.

use super::{KnownFlags, LastKnown};
use crate::layout::Layout;

impl KnownFlags {
    /// It was a spell its controller cast ([`crate::State::was_cast`]) in the turn it left, which
    /// protection from permanents that were cast this turn asks of a source that has left. A
    /// spell never stays on the stack into another turn, so one that entered this turn was cast
    /// this turn. The bit above the three that say who else put a lore counter on it.
    pub(super) const CAST: KnownFlags = KnownFlags(1 << 7);
}

impl<L: Layout> LastKnown<L> {
    /// Whether it was a spell that was cast in the turn it left.
    #[inline]
    pub fn cast_this_turn(&self) -> bool {
        self.flags.contains(KnownFlags::CAST)
    }
}
