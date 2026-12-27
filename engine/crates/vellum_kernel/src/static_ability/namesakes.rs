//! "Each other creature you control with the same name as that creature" and "the number of other
//! Skeletons you control": counts that a static ability reads apart for each permanent it affects.
//!
//! Implements: none. Names the shapes of the amounts, which the layers count.

use vellum_card::{Filter, Objects, Zone};

use super::{ATTACHED_TO_IT, attached_to_it};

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

/// The part of a [`named_as_exiled`] filter that compares names: the permanents that share a name
/// with a card exiled with the permanent that has the ability (see CR 201.2a and see CR 607.2a).
pub const SHARES_EXILED_NAME: Filter = Filter::SameNameAs(&Objects::ExiledWithThis);

/// The parts of the filter of "[permanents] with the same name as the exiled card", if `objects`
/// says that: [`SHARES_EXILED_NAME`] and what else the filter asks. The count is one for all the
/// permanents that the ability affects. A change of the linked cards marks the layers' results
/// stale ([`super::Inputs::LINKED`]), and no layer after the third changes a name.
pub fn named_as_exiled(objects: &Objects) -> Option<&'static [Filter]> {
    if let Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(parts),
    } = objects
        && parts.contains(&SHARES_EXILED_NAME)
    {
        Some(parts)
    } else {
        None
    }
}

/// Whether `objects` is a [`named_as_exiled`] of which `read` accepts every other part.
pub(super) fn counts_named_as_exiled(objects: &Objects, read: &dyn Fn(Filter) -> bool) -> bool {
    named_as_exiled(objects)
        .is_some_and(|parts| (parts.iter()).all(|&part| part == SHARES_EXILED_NAME || read(part)))
}

/// The filter of "other [permanents]", if `objects` says that of each permanent the static ability
/// affects: "+X/+0, where X is the number of other Skeletons you control"
/// leaves out the Skeleton that gets the bonus. [`Objects::Other`] leaves out the permanent with
/// the ability instead.
pub fn others_than_it(objects: &Objects) -> Option<Filter> {
    if let Objects::ExceptThose(&Objects::All {
        zone: Zone::Battlefield,
        filter,
    }) = *objects
    {
        Some(filter)
    } else {
        None
    }
}

/// The part of a [`kin`] filter that compares creature types: the permanents that have a creature
/// type in common with each permanent the static ability affects (see CR 205.3m).
pub const SHARES_ITS_CREATURE_TYPE: Filter = Filter::SharesCreatureTypeWithObjects(&Objects::Those);

/// The parts of the filter of "other [permanents] that share a creature type with it", if `objects`
/// says that: [`SHARES_ITS_CREATURE_TYPE`] and what else the filter asks. "It" is each permanent the
/// static ability affects, which "other" leaves out ([`others_than_it`]).
pub fn kin(objects: &Objects) -> Option<&'static [Filter]> {
    if let Some(Filter::All(parts)) = others_than_it(objects)
        && parts.contains(&SHARES_ITS_CREATURE_TYPE)
    {
        Some(parts)
    } else {
        None
    }
}

/// Whether `read` accepts each part of a count that differs for each permanent the static ability
/// affects ([`namesakes`], [`kin`], [`attached_to_it`], [`others_than_it`]), or `None` of any other
/// count. The part that names the affected permanent is always read: no layer after the third
/// changes a name, layer 4 has settled every creature type before layer 7 reads this count (see
/// CR 613.1d), and no layer changes what a permanent is attached to. Attaching one marks the results stale
/// (`State::attach_to` and `State::unattach`).
pub(super) fn counted_for_each(objects: &Objects, read: &dyn Fn(Filter) -> bool) -> Option<bool> {
    let but = |parts: &[Filter], own: Filter| parts.iter().all(|&part| part == own || read(part));
    if let Some(parts) = namesakes(objects) {
        Some(but(parts, SHARES_ITS_NAME))
    } else if let Some(parts) = kin(objects) {
        Some(but(parts, SHARES_ITS_CREATURE_TYPE))
    } else if let Some(parts) = attached_to_it(objects) {
        Some(but(parts, ATTACHED_TO_IT))
    } else {
        others_than_it(objects).map(read)
    }
}

/// The filter of `objects` where they are the permanents it accepts, or those of them other than
/// the permanent with the ability: "for each color among other legendary permanents you control".
pub(super) const fn permanents_or_others(objects: &Objects) -> Option<Filter> {
    if let Objects::All {
        zone: Zone::Battlefield,
        filter,
    }
    | Objects::Other(&Objects::All {
        zone: Zone::Battlefield,
        filter,
    }) = *objects
    {
        Some(filter)
    } else {
        None
    }
}
