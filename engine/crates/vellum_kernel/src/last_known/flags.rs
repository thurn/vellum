//! The yes-or-no facts a last-known row keeps of a permanent, in two bytes.
//!
//! Implements: none. Stores snapshots requested by the rules.

/// What else a [`super::LastKnown`] row says of the permanent. A row always hashes the low byte, which a
/// `bool` of whether it was a token once took, and hashes the high byte only when it says something
/// ([`KnownFlags::bytes`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KnownFlags(pub(super) u16);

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
    /// It came under its controller's control this turn ([`crate::Memo::CameUnderControlThisTurn`]),
    /// which "unless it came under your control this turn" asks of a source that has left (see CR
    /// 608.2h). The lowest bit of the high byte.
    pub const CAME_UNDER_CONTROL_THIS_TURN: KnownFlags = KnownFlags(1 << 8);
    /// It was monstrous (see CR 701.37b), which an intervening "if this creature is monstrous"
    /// clause rechecks using last known information after the source has left (see CR 603.4,
    /// see CR 608.2h).
    pub const MONSTROUS: KnownFlags = KnownFlags(1 << 10);
    /// It was renowned (see CR 702.112b), which an intervening "if it's renowned" clause asks of
    /// a source that has left the battlefield (see CR 608.2h). Above [`KnownFlags::CAST_BY_ANOTHER`].
    pub const RENOWNED: KnownFlags = KnownFlags(1 << 10);

    /// The low byte and the high byte.
    #[inline]
    pub(super) const fn bytes(self) -> [u8; 2] {
        self.0.to_le_bytes()
    }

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
