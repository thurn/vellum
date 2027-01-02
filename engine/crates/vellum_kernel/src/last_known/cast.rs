//! Whether a permanent that left the battlefield was cast, and the costs paid for its spell.
//!
//! Implements: none. Keeps what "if you cast it" and "if its cost was paid" ask of one that left.

use vellum_card::{CastingKind, CastingKinds, Filter};

use super::{KnownFlags, LastKnown};
use crate::layout::Layout;
use crate::memos::Memo;
use crate::state::State;
use crate::table::GameTable;

impl KnownFlags {
    /// It was a spell its controller cast ([`crate::State::was_cast`]). The bit above the three
    /// that say who else put a lore counter on it.
    pub(super) const CAST: KnownFlags = KnownFlags(1 << 7);

    /// It was a spell a player cast and then lost control of, so [`KnownFlags::CAST`] is not set.
    /// The bit above [`KnownFlags::CAME_UNDER_CONTROL_THIS_TURN`].
    pub(super) const CAST_BY_ANOTHER: KnownFlags = KnownFlags(1 << 9);
}

impl<L: Layout> LastKnown<L> {
    /// Whether it was a spell its controller cast, which became it as it resolved.
    #[inline]
    pub fn was_cast(&self) -> bool {
        self.flags.contains(KnownFlags::CAST)
    }

    /// Whether it was a spell that any player cast ([`crate::State::was_cast_by_anyone`]).
    #[inline]
    pub fn was_cast_by_anyone(&self) -> bool {
        self.was_cast() || self.flags.contains(KnownFlags::CAST_BY_ANOTHER)
    }

    /// Whether a cost of `kind` was paid for the spell it was, which is no other object's: a token
    /// or a permanent that was put onto the battlefield paid none.
    #[inline]
    pub fn paid(&self, kind: CastingKind) -> bool {
        self.paid.contains(kind)
    }

    /// Whether it was a spell that was cast in the turn it left. A spell never stays on the
    /// stack into another turn, so one that entered this turn was cast this turn.
    #[inline]
    pub fn cast_this_turn(&self) -> bool {
        self.was_cast_by_anyone() && self.entered_this_turn()
    }

    /// Whether the spell it was, or the spell that became it, was accepted by `filter` as it
    /// became cast ([`crate::State::cast_matched`]).
    #[inline]
    pub fn cast_matched(&self, t: &GameTable, filter: &Filter) -> bool {
        let bit = t.tallies().cast_filter_bit(filter);
        bit != 0 && self.cast_filters & bit != 0
    }
}

impl<L: Layout> State<L> {
    /// The costs that the permanent in `slot` remembers were paid for its spell.
    pub(super) fn costs_paid(&self, slot: L::Slot) -> CastingKinds {
        (self.memos(slot).iter())
            .find_map(|memo| {
                if let Memo::Paid(paid) = memo {
                    Some(paid)
                } else {
                    None
                }
            })
            .unwrap_or(CastingKinds::NONE)
    }
}
