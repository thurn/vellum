//! The filter of the objects a cost asks a player to choose.

use crate::cost::{Chosen, Cost, CostPart};
use crate::filter::Filter;

/// The filter of the objects a cost is paid with, where it is such a cost: what an
/// [`crate::Effect::Unless`] may have its player discard, or an [`crate::Effect::MayPay`] may have its player
/// tap. Of a choice of costs, as forage is, the one that says which objects pay it: a Food.
pub(super) const fn chosen_for(cost: &Cost) -> Option<&Filter> {
    match cost.parts() {
        [CostPart::Chosen(_, Chosen { filter, .. })] => Some(filter),
        [CostPart::OneOf(costs)] => chosen_among(costs),
        _ => None,
    }
}

/// [`chosen_for`] of a choice of `costs`, the first that names the objects that pay it.
#[cold]
#[inline(never)]
const fn chosen_among(costs: &[Cost]) -> Option<&Filter> {
    let mut i = 0;
    while i < costs.len() {
        if let Some(filter) = chosen_for(&costs[i])
            && !matches!(filter, Filter::Any)
        {
            return Some(filter);
        }
        i += 1;
    }
    None
}
