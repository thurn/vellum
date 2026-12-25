//! Neighbours of what a permanent met earlier in the turn: "dealt damage this turn by [a
//! source]" ([`Filter::DealtDamageByMatchingThisTurn`]) and "blocked or was blocked by [a
//! creature] this turn" ([`Filter::BlockedOrBlockedByMatchingThisTurn`]). The other object is of
//! another kind, or of any.

use vellum_card::Filter;

use super::super::{Neighbours, leak};
use super::{Scope, filters_matching};

pub(super) fn parts(
    filter: Filter,
    rebuild: &dyn Fn(Filter) -> Filter,
    valid: &dyn Fn(Filter) -> bool,
) -> Neighbours<Filter> {
    let (other, wrap): (&Filter, fn(&'static Filter) -> Filter) =
        if let Filter::DealtDamageByMatchingThisTurn(other) = filter {
            (other, Filter::DealtDamageByMatchingThisTurn)
        } else if let Filter::BlockedOrBlockedByMatchingThisTurn(other) = filter {
            (other, Filter::BlockedOrBlockedByMatchingThisTurn)
        } else {
            return Vec::new();
        };
    let accepts = |f: Filter| valid(rebuild(wrap(leak(f))));
    let mut out: Neighbours<Filter> = filters_matching(*other, Scope::Battlefield, &accepts)
        .into_iter()
        .map(|(name, f)| (format!("met this turn {name}"), wrap(leak(f))))
        .collect();
    if *other != Filter::Any && accepts(Filter::Any) {
        out.push(("met anything this turn".to_owned(), wrap(&Filter::Any)));
    }
    out
}
