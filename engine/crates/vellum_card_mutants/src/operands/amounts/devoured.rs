//! Neighbouring values of the number of permanents devoured that a filter accepts.

use vellum_card::{Amount, Filter, Objects};

use super::super::super::Neighbours;
use super::super::super::leak;
use super::super::super::targets::{Scope, filters_in};

/// Everything devoured, and what another filter accepts.
pub(super) fn matching(which: Objects, filter: Filter) -> Neighbours<Amount> {
    let mut out = vec![("everything devoured".to_owned(), Amount::Devoured(which))];
    out.extend(
        filters_in(filter, Scope::Battlefield)
            .into_iter()
            .map(|(name, filter)| (name, Amount::DevouredMatching(which, leak(filter)))),
    );
    out
}
