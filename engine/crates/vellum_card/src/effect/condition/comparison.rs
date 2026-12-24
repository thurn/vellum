//! How a condition compares two amounts.

#[cfg(doc)]
use crate::effect::Amount;

/// How one [`Amount`] is held against another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Comparison {
    /// "N or more", "at least", "greater than or equal to".
    AtLeast,
    /// "N or fewer", "N or less", "at most".
    AtMost,
    /// "Exactly", "equal to".
    Equal,
    /// "More than", "greater than".
    MoreThan,
    /// "Fewer than", "less than".
    LessThan,
}

impl Comparison {
    /// Whether `left` is this to `right`: 3 is [`Comparison::AtLeast`] 2. The amounts are as
    /// wide as any the game counts, a life total among them.
    #[inline]
    pub const fn holds(self, left: i32, right: i32) -> bool {
        self.holds_wide(left as i64, right as i64)
    }

    /// Compares evaluated quantities that can exceed a signed 32-bit integer.
    #[inline]
    pub const fn holds_wide(self, left: i64, right: i64) -> bool {
        match self {
            Comparison::AtLeast => left >= right,
            Comparison::AtMost => left <= right,
            Comparison::Equal => left == right,
            Comparison::MoreThan => left > right,
            Comparison::LessThan => left < right,
        }
    }
}
