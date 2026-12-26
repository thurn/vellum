//! "Each Equipment attached to it": a count that a static ability reads apart for each permanent it
//! affects.
//!
//! Implements: none. Names the shape of the amount, which the layers count.

use vellum_card::{Filter, Objects, Zone};

/// The part of an [`attached_to_it`] filter that asks what a permanent is attached to: each
/// permanent the static ability affects (see CR 301.5, see CR 303.4).
pub const ATTACHED_TO_IT: Filter = Filter::AttachedTo(&Objects::Those);

/// The parts of the filter of "[permanents] attached to it", if `objects` says that:
/// [`ATTACHED_TO_IT`] and what else the filter asks. "It" is each permanent the static ability
/// affects.
pub fn attached_to_it(objects: &Objects) -> Option<&'static [Filter]> {
    if let Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(parts),
    } = objects
        && parts.contains(&ATTACHED_TO_IT)
    {
        Some(parts)
    } else {
        None
    }
}
