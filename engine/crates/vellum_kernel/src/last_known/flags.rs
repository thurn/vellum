//! The yes-or-no facts a last-known row keeps of a permanent, in one byte.
//!
//! Implements: none. Stores snapshots requested by the rules.

/// What else a [`super::LastKnown`] row says of the permanent, in one byte: the byte a `bool` of whether
/// it was a token took, which it hashes as.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct KnownFlags(pub(super) u8);

impl KnownFlags {
    pub const NONE: KnownFlags = KnownFlags(0);
    /// It was a token.
    pub const TOKEN: KnownFlags = KnownFlags(1 << 0);
    /// It was saddled (see CR 702.171b), which the rulings of a saddled Mount's attack
    /// trigger read from a Mount that has left the battlefield.
    pub const SADDLED: KnownFlags = KnownFlags(1 << 1);
    /// It entered the battlefield this turn ([`crate::trackers::Tracker::EnteredThisTurn`]), which a damage
    /// modifier asks of a source that has left (see CR 608.2h).
    pub const ENTERED_THIS_TURN: KnownFlags = KnownFlags(1 << 2);

    /// Whether every flag of `other` is set.
    #[inline]
    #[must_use]
    pub const fn contains(self, other: KnownFlags) -> bool {
        self.0 & other.0 == other.0
    }

    /// The flags of both.
    #[inline]
    #[must_use]
    pub const fn union(self, other: KnownFlags) -> KnownFlags {
        KnownFlags(self.0 | other.0)
    }

    /// `flag` if `on`, else none.
    #[inline]
    #[must_use]
    pub const fn when(on: bool, flag: KnownFlags) -> KnownFlags {
        if on { flag } else { KnownFlags::NONE }
    }
}
