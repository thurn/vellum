//! Neighbours of a "spell that targets" filter ([`Filter::Targets`]): "targets" and "targets
//! only" are each other's neighbours, as a card writer could mistake one for the other.

use vellum_card::{Filter, Trigger};
use vellum_card::trigger::Subject;

use super::{Neighbours, leak, leak_slice};

/// `filter` with the `only` of one "spell that targets" in it flipped, for each it holds.
pub(super) fn only_flips(filter: Filter) -> Neighbours<Filter> {
    match filter {
        Filter::Targets { what, only } => vec![(
            format!("targets only {}", !only),
            Filter::Targets { what, only: !only },
        )],
        Filter::Not(inner) => only_flips(*inner)
            .into_iter()
            .map(|(name, inner)| (name, Filter::Not(leak(inner))))
            .collect(),
        Filter::All(parts) | Filter::AnyOf(parts) => {
            let mut out = Vec::new();
            for (i, &part) in parts.iter().enumerate() {
                for (name, changed) in only_flips(part) {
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

/// `trigger` with the `only` of a "spell that targets" in its subject's filter flipped.
pub(super) fn subject_only_flips(trigger: &Trigger) -> Neighbours<Trigger> {
    let (filter, wrap): (Filter, fn(Filter) -> Subject) = match trigger.subject {
        Subject::A(filter) => (filter, Subject::A),
        Subject::Another(filter) => (filter, Subject::Another),
        Subject::ThisOr(filter) => (filter, Subject::ThisOr),
        _ => return Vec::new(),
    };
    only_flips(filter)
        .into_iter()
        .map(|(name, filter)| {
            (
                name,
                Trigger {
                    subject: wrap(filter),
                    ..*trigger
                },
            )
        })
        .collect()
}
