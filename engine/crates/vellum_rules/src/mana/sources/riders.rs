//! How often a payment plan gives the spell it pays for a rider of the mana it spends.
//!
//! Implements: none. Counts the mana with riders that a plan spends (see CR 106.6a).

use vellum_kernel::mana_memory::REMEMBERED_MANA;

use super::super::rich;
use super::super::solver::RememberedSet;
use super::{Class, PlanRef, Sources};
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _, Table as _};
use crate::state::State;

/// For each of `remembered`, the entries of `player`'s pool a payment accepts, those before it
/// that are the same mana, a bit each.
pub(super) fn same_before<L: Layout>(
    s: &State<L>,
    player: Seat,
    remembered: &[(u8, u8, bool)],
) -> L::Queue<RememberedSet, REMEMBERED_MANA> {
    let mut same: L::Queue<RememberedSet, REMEMBERED_MANA> = Default::default();
    let held = s.player(player).remembered_mana();
    for (i, &(place, ..)) in remembered.iter().enumerate() {
        let before = (remembered[..i].iter().enumerate())
            .filter(|&(_, &(earlier, ..))| held[usize::from(earlier)] == held[usize::from(place)])
            .fold(0, |bits, (j, _)| bits | 1 << j);
        same.push_bounded(before);
    }
    same
}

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

    /// Whether a plan that spends the remembered mana in `spent` may spend entry `i` too: only
    /// after every entry before it that is the same mana. Which of two {R} from one ability a
    /// payment spends is no choice, so only one of the plans that differ in that is a plan.
    #[inline]
    pub(in crate::mana) fn spends_in_order(&self, spent: RememberedSet, i: usize) -> bool {
        let same = self.same_before.as_slice()[i];
        spent & same == same
    }

    /// Every entry of the remembered mana.
    pub(in crate::mana) fn all_remembered(&self) -> RememberedSet {
        (0..self.remembered().len()).fold(0, |bits, i| bits | 1 << i)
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
