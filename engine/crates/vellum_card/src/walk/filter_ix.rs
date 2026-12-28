//! [`FilterIx`]: which of an ability's filters a question asks with.

#[cfg(doc)]
use crate::ability::Ability;
use crate::ids::Seat;
#[cfg(doc)]
use core::num::NonZeroU8;

/// Which of an ability's filters a question asks with: the place of the first filter equal to
/// it among those [`Ability::filters`] meets. Stored one-based in a [`NonZeroU8`] so
/// `Option<FilterIx>` fits in one byte on a decision, where the filter itself would not fit.
///
/// The highest values, one for each seat, name no filter. A choice made after a look at a hand
/// has no filter, so its byte says whose hand was looked at ([`FilterIx::looked_at_hand_of`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FilterIx(pub(super) core::num::NonZeroU8);

impl FilterIx {
    /// The first of the values that say whose hand was looked at.
    #[allow(clippy::cast_possible_truncation, reason = "a table has six seats")]
    pub(super) const LOOKED_AT: u8 = u8::MAX - (Seat::MAX as u8 - 1);

    /// Says that `seat`'s hand was looked at.
    #[must_use]
    pub fn looked_at_hand_of(seat: Seat) -> FilterIx {
        let value = (FilterIx::LOOKED_AT..=u8::MAX)
            .zip(Seat::ALL)
            .find(|&(_, s)| s == seat);
        let value = value.and_then(|(value, _)| core::num::NonZeroU8::new(value));
        FilterIx(value.expect("a value for every seat"))
    }

    /// Whose hand was looked at, if this says so.
    pub fn looked_at(self) -> Option<Seat> {
        let at = self.0.get().checked_sub(FilterIx::LOOKED_AT)?;
        Seat::ALL.get(usize::from(at)).copied()
    }
}
