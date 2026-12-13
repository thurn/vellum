//! Neighbours of a combat role in a target's filter: "attacking", "blocking", "blocked" and
//! "unblocked" creatures are each other's neighbours, as a card writer could mistake one for
//! another.

use vellum_card::{Ability, Filter};

use super::{Neighbours, leak, leak_slice};

/// The combat roles a filter can name.
const ROLES: [(Filter, &str); 4] = [
    (Filter::Attacking, "Filter::Attacking"),
    (Filter::Blocking, "Filter::Blocking"),
    (Filter::Blocked, "Filter::Blocked"),
    (Filter::Unblocked, "Filter::Unblocked"),
];

/// `filter` with one combat role in it replaced by another, for each role it names.
pub(super) fn role_swaps(filter: Filter) -> Neighbours<Filter> {
    match filter {
        Filter::Attacking | Filter::Blocking | Filter::Blocked | Filter::Unblocked => ROLES
            .iter()
            .filter(|(role, _)| *role != filter)
            .map(|&(role, name)| (format!("role {name}"), role))
            .collect(),
        Filter::Not(inner) => role_swaps(*inner)
            .into_iter()
            .map(|(name, inner)| (name, Filter::Not(leak(inner))))
            .collect(),
        Filter::All(parts) | Filter::AnyOf(parts) => {
            let mut out = Vec::new();
            for (i, &part) in parts.iter().enumerate() {
                for (name, changed) in role_swaps(part) {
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

/// `ability` with one combat role in the filter of its target `j` replaced by another.
pub(super) fn target_role_swaps(ability: &Ability, j: usize) -> Neighbours<Ability> {
    role_swaps(ability.targets()[j].filter)
        .into_iter()
        .map(|(name, filter)| {
            let mut specs = ability.targets().to_vec();
            specs[j].filter = filter;
            (name, ability.targeting(leak_slice(specs)))
        })
        .collect()
}
