//! Neighbours of what a permanent met earlier in the turn: "dealt damage this turn by [a
//! source]" ([`Filter::DealtDamageByMatchingThisTurn`]) and "blocked or was blocked by [a
//! creature] this turn" ([`Filter::BlockedOrBlockedByMatchingThisTurn`]). The other object is of
//! another kind, or of any. And how many of a kind dealt its controller combat damage
//! ([`Filter::ControlledByDealtCombatDamageBy`]).

use vellum_card::Filter;

use super::super::{Neighbours, leak};
use super::{Scope, filters_matching};

pub(super) fn parts(
    filter: Filter,
    rebuild: &dyn Fn(Filter) -> Filter,
    valid: &dyn Fn(Filter) -> bool,
) -> Neighbours<Filter> {
    if let Filter::ControlledByDealtCombatDamageBy { sources, at_least } = filter {
        return damager_parts(sources, at_least, rebuild, valid);
    }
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

/// "Three or more Pirates": one fewer, one more, or as many of another kind.
fn damager_parts(
    sources: &'static Filter,
    at_least: u8,
    rebuild: &dyn Fn(Filter) -> Filter,
    valid: &dyn Fn(Filter) -> bool,
) -> Neighbours<Filter> {
    let by = |sources, at_least| Filter::ControlledByDealtCombatDamageBy { sources, at_least };
    let accepts = |f: Filter| valid(rebuild(by(leak(f), at_least)));
    let mut out: Neighbours<Filter> = filters_matching(*sources, Scope::Battlefield, &accepts)
        .into_iter()
        .map(|(name, f)| (format!("damaged by {name}"), by(leak(f), at_least)))
        .collect();
    if *sources != Filter::Any && accepts(Filter::Any) {
        out.push(("damaged by anything".to_owned(), by(&Filter::Any, at_least)));
    }
    let counts = [at_least.checked_sub(1), at_least.checked_add(1)];
    for n in counts.into_iter().flatten().filter(|&n| n > 0) {
        out.push((format!("damaged by at least {n}"), by(sources, n)));
    }
    out
}
