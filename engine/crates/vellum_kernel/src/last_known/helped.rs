//! How many creatures had crewed a permanent and how many times it had mutated, as it left the
//! battlefield, in one [`Layout::Count`].
//!
//! Implements: none. Stores snapshots requested by the rules.

use crate::fit::Misfit;
use crate::fixed::Full;
use crate::layout::{Layout, Number as _, Small, UnsignedNumber as _};

/// Two counts of a [`super::LastKnown`] row, each in half of the bits: up to 15 each in [`Small`],
/// whose rows have no byte left for a count of its own. A game with more goes on in
/// [`crate::Large`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Helped<L: Layout = Small>(L::Count);

impl Copy for Helped<Small> {}

impl<L: Layout> Helped<L> {
    const HALF: usize = size_of::<L::Count>() * 4;
    const MOST: u64 = (1 << Self::HALF) - 1;

    /// Both counts, or [`Full`] if one is past its half.
    pub(crate) fn new(crewers: u8, times_mutated: u64) -> Result<Self, Full> {
        let crewers = u64::from(crewers);
        if crewers.max(times_mutated) > Self::MOST {
            return Err(Full::here());
        }
        L::Count::try_from_u64(times_mutated << Self::HALF | crewers)
            .map(Helped)
            .ok_or_else(Full::here)
    }

    /// The same counts in layout `M`, which has room for them ([`Helped::fits`]).
    pub(crate) fn relayout<M: Layout>(&self) -> Helped<M> {
        Helped::new(self.crewers(), self.times_mutated())
            .expect("the counts of a row fit the layout")
    }

    /// Whether both counts fit layout `M`.
    pub(crate) fn fits<M: Layout>(&self) -> Result<(), Misfit> {
        for count in [self.crewers().into(), self.times_mutated()] {
            if count > Helped::<M>::MOST {
                return Err(Misfit::ValueOutOfRange {
                    quantity: "crewers or mutations of a permanent that left",
                    value: i64::try_from(count).unwrap_or(i64::MAX),
                    min: 0,
                    max: i64::try_from(Helped::<M>::MOST).unwrap_or(i64::MAX),
                });
            }
        }
        Ok(())
    }

    /// How many creatures had crewed it that turn ([`crate::State::crewers`]).
    pub fn crewers(&self) -> u8 {
        u8::try_from(self.0.to_u64() & Self::MOST).unwrap_or(u8::MAX)
    }

    /// How many times it had mutated ([`crate::State::times_mutated`]).
    pub fn times_mutated(&self) -> u64 {
        self.0.to_u64() >> Self::HALF
    }
}
