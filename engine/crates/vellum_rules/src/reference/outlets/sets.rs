//! The permanents an outlet's cost may take in the brute-force search.
//!
//! Implements: none. Lists the choices of the brute-force payability check.

use crate::card::{CostAction, Measure};
use crate::filter::Evaluate;
use crate::layout::Layout;

use super::{Brute, GONE, OutletCost, UNTAPPED};

impl<L: Layout> Brute<'_, L> {
    /// Every set of places `outlet`, of the permanent at place `i`, may take for its cost.
    pub(super) fn sets(&self, outlet: &OutletCost, i: usize, status: &[u8]) -> Vec<Vec<usize>> {
        let Measure::Count(n) = outlet.chosen.measure else {
            unreachable!("an outlet cost takes a count of permanents")
        };
        let mut sets = vec![Vec::new()];
        for _ in 0..n {
            sets = (sets.iter())
                .flat_map(|set: &Vec<usize>| {
                    let from = set.last().map_or(0, |&last| last + 1);
                    (from..status.len())
                        .filter(|&j| self.accepts(outlet, i, j, status))
                        .map(|j| set.iter().copied().chain([j]).collect())
                })
                .collect();
        }
        sets
    }

    /// Whether `outlet`, of the permanent at place `i`, may take the permanent at place `j`,
    /// which a search for one outcome sacrifices only where the outcome says it is gone.
    fn accepts(&self, outlet: &OutletCost, i: usize, j: usize, status: &[u8]) -> bool {
        let slot = self.permanents[j].slot;
        status[j] != GONE
            && !(outlet.chosen.other && i == j)
            && !(outlet.action == CostAction::Tap
                && (status[j] != UNTAPPED || (outlet.taps_itself && i == j)))
            && !(outlet.action == CostAction::Sacrifice
                && self.target.is_some_and(|t| t.status[j] != GONE))
            && outlet
                .chosen
                .filter
                .matches(self.s, self.t, slot, self.player, &outlet.words)
    }
}
