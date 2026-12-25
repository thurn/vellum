//! "Each other creature you control with the same name as that creature": a count that a static
//! ability reads apart for each permanent it affects.
//!
//! Implements: none. Names the shape of the amount, which the layers count.

use vellum_card::{Filter, Objects, Zone};

/// The part of a [`namesakes`] filter that compares names: the permanents that share a name with
/// each permanent the static ability affects (see CR 201.2a).
pub const SHARES_ITS_NAME: Filter = Filter::SameNameAs(&Objects::Those);

/// The parts of the filter of "other [permanents] with the same name as that [permanent]", if
/// `objects` says that: [`SHARES_ITS_NAME`] and what else the filter asks. "That" is each permanent
/// the static ability affects, and "other" leaves that one out, not the permanent with the ability.
pub fn namesakes(objects: &Objects) -> Option<&'static [Filter]> {
    if let Objects::Other(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(parts),
    }) = objects
        && parts.contains(&SHARES_ITS_NAME)
    {
        Some(parts)
    } else {
        None
    }
}
