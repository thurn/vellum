//! Neighbours of a modification or a color count in a filter: "modified" and "equipped" each
//! have the other and "with a counter on it" as neighbours, as a card writer could take one
//! part of "modified" (CR 700.9) for the whole, and "multicolored" has "colored". A filter that
//! names "with a counter on it" or "colored" gets none of these: the cards that say them were
//! written before these filters, and their scenarios were not built to tell them apart.

use vellum_card::Filter;

use super::targets::{Scope, filters_matching};
use super::{Neighbours, leak, leak_slice};

/// The parts of "modified" a filter can name, and the whole.
const MODIFICATIONS: [(Filter, &str); 3] = [
    (Filter::Modified, "Filter::Modified"),
    (Filter::Equipped, "Filter::Equipped"),
    (Filter::WithCounter(None), "Filter::WithCounter(None)"),
];

/// Neighbours of "with [an Equipment] attached to it": equipped with any Equipment, and with
/// another one.
pub(super) fn equipment_parts(
    equipment: &'static Filter,
    rebuild: &dyn Fn(Filter) -> Filter,
    valid: &dyn Fn(Filter) -> bool,
) -> Neighbours<Filter> {
    let wrap = |equipment| Filter::EquippedWith(leak(equipment));
    let mut out: Neighbours<Filter> = Vec::new();
    if valid(rebuild(Filter::Equipped)) {
        out.push(("equipped with anything".to_owned(), Filter::Equipped));
    }
    let others = filters_matching(*equipment, Scope::Battlefield, &|f| valid(rebuild(wrap(f))));
    out.extend((others.into_iter()).map(|(name, f)| (format!("equipped with {name}"), wrap(f))));
    out
}

/// Neighbours of "controlled by a player who controls that many or fewer [permanents]": one fewer,
/// one more, and as many of other permanents.
pub(super) fn counted_parts(
    most: u8,
    counted: &'static Filter,
    rebuild: &dyn Fn(Filter) -> Filter,
    valid: &dyn Fn(Filter) -> bool,
) -> Neighbours<Filter> {
    let mut out: Neighbours<Filter> = [most.saturating_sub(1), most.saturating_add(1)]
        .into_iter()
        .filter(|&other| other != most)
        .map(|other| {
            (
                format!("{other} or fewer"),
                Filter::ControllerHasAtMost(other, counted),
            )
        })
        .collect();
    let wrap = |counted| Filter::ControllerHasAtMost(most, leak(counted));
    let others = filters_matching(*counted, Scope::Battlefield, &|f| valid(rebuild(wrap(f))));
    out.extend((others.into_iter()).map(|(name, f)| (format!("few of {name}"), wrap(f))));
    out
}

/// Neighbours of "whose controller controls [a permanent]": one who controls another kind of
/// permanent.
pub(super) fn controlled_parts(
    controlled: &'static Filter,
    rebuild: &dyn Fn(Filter) -> Filter,
    valid: &dyn Fn(Filter) -> bool,
) -> Neighbours<Filter> {
    let wrap = |controlled| Filter::ControllerControls(leak(controlled));
    let others = filters_matching(*controlled, Scope::Battlefield, &|f| {
        valid(rebuild(wrap(f)))
    });
    (others.into_iter())
        .map(|(name, f)| (format!("whose controller controls {name}"), wrap(f)))
        .collect()
}

/// "That attacked this turn", whomever it attacked, for a filter that asks for an attack on you.
pub(super) fn any_attack() -> Neighbours<Filter> {
    vec![("attacked anybody".to_owned(), Filter::AttackedThisTurn)]
}

/// "That was dealt damage this turn", of any kind and by anything, for a filter that asks for
/// noncombat damage or for damage by one creature.
pub(super) fn any_damage() -> Neighbours<Filter> {
    vec![(
        "dealt damage by anything".to_owned(),
        Filter::DealtDamageThisTurn,
    )]
}

/// "That you've put a counter on this turn", of any kind, for a filter that asks for +1/+1 counters.
pub(super) fn any_counter() -> Neighbours<Filter> {
    vec![(
        "given a counter of any kind".to_owned(),
        Filter::PutCounterOnThisTurn,
    )]
}

/// `filter` with "modified" or "equipped" replaced by another modification, or "multicolored"
/// by "colored", for each one it names.
pub(super) fn swaps(filter: Filter) -> Neighbours<Filter> {
    match filter {
        Filter::Modified | Filter::Equipped => MODIFICATIONS
            .iter()
            .filter(|(each, _)| *each != filter)
            .map(|&(each, name)| (format!("modification {name}"), each))
            .collect(),
        Filter::Multicolored => vec![("colors Filter::Colored".to_owned(), Filter::Colored)],
        Filter::ColorCount(_) => vec![(
            "colors Filter::Multicolored".to_owned(),
            Filter::Multicolored,
        )],
        Filter::Not(inner) => swaps(*inner)
            .into_iter()
            .map(|(name, inner)| (name, Filter::Not(leak(inner))))
            .collect(),
        Filter::All(parts) | Filter::AnyOf(parts) => {
            let mut out = Vec::new();
            for (i, &part) in parts.iter().enumerate() {
                for (name, changed) in swaps(part) {
                    let mut parts = parts.to_vec();
                    parts[i] = changed;
                    let parts = leak_slice(parts);
                    out.push((
                        name,
                        if matches!(filter, Filter::All(_)) {
                            Filter::All(parts)
                        } else {
                            Filter::AnyOf(parts)
                        },
                    ));
                }
            }
            out
        }
        _ => Vec::new(),
    }
}
