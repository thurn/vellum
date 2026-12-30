//! Neighbouring values of what a resolution destroyed, sacrificed or exiled that a filter matched.

use vellum_card::{Amount, Filter};

use super::super::super::Neighbours;
use super::super::super::leak;
use super::super::super::targets::{Scope, filters_in};

/// Everything destroyed, and what another filter matched.
pub(super) fn destroyed(filter: Filter) -> Neighbours<Amount> {
    let mut out = vec![("everything destroyed".to_owned(), Amount::DestroyedThisWay)];
    out.extend(others(filter, Amount::DestroyedMatching));
    out
}

/// What another filter matched of what was sacrificed.
pub(super) fn sacrificed(filter: Filter) -> Neighbours<Amount> {
    others(filter, Amount::SacrificedMatching).collect()
}

/// The total power of what another filter matched.
pub(super) fn power_exiled(filter: Filter) -> Neighbours<Amount> {
    others(filter, Amount::PowerExiledMatching).collect()
}

fn others(
    filter: Filter,
    build: fn(&'static Filter) -> Amount,
) -> impl Iterator<Item = (String, Amount)> {
    filters_in(filter, Scope::Battlefield)
        .into_iter()
        .map(move |(name, filter)| (name, build(leak(filter))))
}
