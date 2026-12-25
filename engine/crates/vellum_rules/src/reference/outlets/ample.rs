//! The costs no payment with outlets can meet, however much mana it makes.
//!
//! Implements: none. Bounds the brute-force payability check.

use std::collections::BTreeSet;

use crate::card::ManaCost;
use crate::layout::Layout;

use super::super::{UNITS, reference_pays};
use super::Permanent;

/// Whether `cost` could be paid with as much as it asks for of every kind of mana in `pool` or
/// that a mana ability of `permanents` makes. Where it could not, no order of the abilities
/// pays it, and the search would try them all to say so: ten lands that make mana of any color
/// have 165,504 positions, none of which pays {C}, and random games asked that at every
/// decision, seconds each time.
pub(super) fn could_pay<L: Layout>(
    permanents: &[Permanent<L>],
    pool: &[u8],
    cost: ManaCost,
) -> bool {
    let own = (permanents.iter())
        .flat_map(|p| &p.own_mana)
        .flat_map(|own| &own.activation.makes)
        .flat_map(|(made, only_cost)| made.iter().chain(only_cost));
    let outlets = (permanents.iter())
        .flat_map(|p| &p.outlets)
        .flat_map(|outlet| outlet.makes.iter().flat_map(|(_, makes)| makes))
        .flat_map(|(made, only_cost)| made.iter().chain(only_cost));
    let units: BTreeSet<u8> = pool.iter().chain(own).chain(outlets).copied().collect();
    let each = usize::try_from(cost.total(0)).expect("a cost fits a usize");
    if units.len() * each > UNITS {
        // More units than the reference matches: the search decides.
        return true;
    }
    let ample: Vec<u8> = (units.iter())
        .flat_map(|&unit| std::iter::repeat_n(unit, each))
        .collect();
    reference_pays(&ample, cost)
}
