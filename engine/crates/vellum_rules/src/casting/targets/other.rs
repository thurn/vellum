//! "Target creatures and/or other planeswalkers": alternatives of which only some leave out the
//! ability's source, so [`crate::card::TargetSpec::other`], which leaves it out of every one,
//! would say too much.
//!
//! Implements: none. Reads "other" inside a target's filter for the parent module.

use vellum_card::{Filter, Objects};

/// Whether `filter` says "other" of the ability's source in one of its parts.
pub(super) fn is_said(filter: &Filter) -> bool {
    if let Filter::All(parts) | Filter::AnyOf(parts) = filter {
        parts.iter().any(is_said)
    } else {
        refuses_source(filter)
    }
}

/// Whether `filter` is itself the word "other".
const fn refuses_source(filter: &Filter) -> bool {
    matches!(filter, Filter::Not(Filter::OneOf(Objects::This)))
}

/// Whether the ability's source passes `filter`, whose parts that say "other" refuse it. Every
/// other part is read by `passes`. So Sorin, Lord of Innistrad's third ability can target him
/// only while he is a creature, as his ruling says.
#[cold]
#[inline(never)]
pub(super) fn source_passes(filter: &Filter, passes: &dyn Fn(&Filter) -> bool) -> bool {
    if let Filter::All(parts) = filter {
        parts.iter().all(|part| source_passes(part, passes))
    } else if let Filter::AnyOf(parts) = filter {
        parts.iter().any(|part| source_passes(part, passes))
    } else {
        !refuses_source(filter) && passes(filter)
    }
}
