//! Neighbours of a modification or a color count in a filter: "modified" and "equipped" each
//! have the other and "with a counter on it" as neighbours, as a card writer could take one
//! part of "modified" (CR 700.9) for the whole, and "multicolored" has "colored". A filter that
//! names "with a counter on it" or "colored" gets none of these: the cards that say them were
//! written before these filters, and their scenarios were not built to tell them apart.

use vellum_card::{Ability, Filter};

use super::{Neighbours, leak, leak_slice};

/// The parts of "modified" a filter can name, and the whole.
const MODIFICATIONS: [(Filter, &str); 3] = [
    (Filter::Modified, "Filter::Modified"),
    (Filter::Equipped, "Filter::Equipped"),
    (Filter::WithCounter(None), "Filter::WithCounter(None)"),
];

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

/// `ability` with one modification or color count in the filter of its target `j` replaced
/// by its neighbour.
pub(super) fn target_swaps(ability: &Ability, j: usize) -> Neighbours<Ability> {
    swaps(ability.targets()[j].filter)
        .into_iter()
        .map(|(name, filter)| {
            let mut specs = ability.targets().to_vec();
            specs[j].filter = filter;
            (name, ability.targeting(leak_slice(specs)))
        })
        .collect()
}
