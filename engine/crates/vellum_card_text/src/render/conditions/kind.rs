//! What kind of object a filter names.

use crate::filter::Filter;

/// The part of a target's filter that names what kind of object it is, for "that artifact":
/// its card types, without "with mana value X or less" or who controls it.
pub(in crate::render) fn kind_of(filter: Filter) -> Filter {
    filter.conjunction().map_or(filter, |parts| {
        parts
            .iter()
            .copied()
            .find(|part| matches!(part, Filter::Types(_)))
            .unwrap_or(Filter::Any)
    })
}
