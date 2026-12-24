//! How often a payment plan gives the spell it pays for a rider of the mana it spends.
//!
//! Implements: none. Counts the mana with riders that a plan spends (see CR 106.6a).

use super::super::rich;
use super::{Class, PlanRef, Sources};
use crate::layout::{Layout, Table as _};

impl<L: Layout> Sources<L> {
    #[inline]
    pub(in crate::mana) fn has_rider(&self) -> bool {
        self.rider_remembered != 0
            || self.rider_classes != 0
            || self.classes().len() > 32
            || rich::has_rider(&self.extras)
    }

    /// Whether plans that spend different amounts of mana with a rider are different choices.
    #[inline]
    pub(in crate::mana) fn counts_riders(&self) -> bool {
        self.counts_riders
    }

    /// How often a plan gives the spell a rider: a plan that does has a different outcome from one
    /// that doesn't (see CR 106.6). Riders that do the same thing however often a spell gets them,
    /// as "that spell can't be countered" is, count once, and an ability that triggers for each
    /// mana spent counts for each (see CR 106.6a).
    #[inline]
    pub(in crate::mana) fn rides(&self, plan: PlanRef<'_, L>) -> u64 {
        if !self.memory {
            return 0;
        }
        let times = self.riders(plan);
        if self.counts_riders {
            times
        } else {
            times.min(1)
        }
    }

    /// The units of mana with a rider that `plan` spends.
    fn riders(&self, plan: PlanRef<'_, L>) -> u64 {
        let mut times = u64::from((self.rider_remembered & plan.remembered).count_ones());
        let units = |class: &Class<L>, taps: u8| u64::from(taps) * u64::from(class.amount);
        let mut bits = self.rider_classes;
        while bits != 0 {
            let i = bits.trailing_zeros() as usize;
            times += units(&self.classes()[i], plan.taps[i]);
            bits &= bits - 1;
        }
        if self.classes().len() > 32 {
            times += (self.classes()[32..].iter())
                .zip(&plan.taps.as_slice()[32..])
                .filter(|(c, _)| c.has_rider())
                .map(|(c, &n)| units(c, n))
                .sum::<u64>();
        }
        times + rich::rides(&self.extras, plan.sequence)
    }
}
