//! Which rule changes about a group of permanents are checked, each of which [`PermanentRule`]
//! describes.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{Filter, Governed, Objects, PermanentRule, Players, Zone};

use super::{RuleKind, Unchecked, of_a_permanent};

/// The kind of a ban on transforming or on sacrificing permanents.
pub(super) fn of_transform_or_sacrifice(what: Governed) -> Result<RuleKind, Unchecked> {
    if let Governed::Transform(permanents) = what {
        of_transforming(permanents)
    } else if let Governed::BeSacrificed(permanents) = what {
        of_sacrificing(permanents)
    } else {
        Err(Unchecked::Rule)
    }
}

/// The kind of "can't transform": of the permanent that says it, of the one that is attached to, or
/// of those on the battlefield a filter accepts, read for the controller of the one that says it
/// ("Non-Human Werewolves you control can't transform").
fn of_transforming(permanents: Objects) -> Result<RuleKind, Unchecked> {
    if let Objects::All {
        zone: Zone::Battlefield,
        filter,
    } = permanents
        && !of_a_permanent(filter)
    {
        return Err(Unchecked::Filter);
    }
    if matches!(
        permanents,
        Objects::This
            | Objects::AttachedTo
            | Objects::All {
                zone: Zone::Battlefield,
                ..
            }
    ) {
        Ok(RuleKind::CantTransform)
    } else {
        Err(Unchecked::Rule)
    }
}

/// The kind of "can't be sacrificed": of the permanent that says it, or of those on the battlefield
/// a filter accepts, read for the controller of the one that says it ("You can't sacrifice Treasure
/// tokens").
fn of_sacrificing(permanents: Objects) -> Result<RuleKind, Unchecked> {
    if let Objects::All {
        zone: Zone::Battlefield,
        filter,
    } = permanents
    {
        if of_a_permanent(filter) {
            Ok(RuleKind::CantBeSacrificed)
        } else {
            Err(Unchecked::Filter)
        }
    } else if permanents == Objects::This {
        Ok(RuleKind::CantBeSacrificed)
    } else {
        Err(Unchecked::Rule)
    }
}

/// The kind of a rule about permanents: each is asked where the rules can find what it is about.
pub(super) fn of_permanents(
    permanents: Objects,
    rule: PermanentRule,
) -> Result<RuleKind, Unchecked> {
    match (rule, permanents) {
        // "Creatures you control": read as an ability of one would be activated.
        (
            PermanentRule::ActivateAsThoughHasty,
            Objects::All {
                zone: Zone::Battlefield,
                filter,
            },
        ) => {
            if of_a_permanent(filter) {
                Ok(RuleKind::ActivatesAsThoughHasty)
            } else {
                Err(Unchecked::Filter)
            }
        }
        // "Creatures you control": read as damage is compared with what is lethal. "Planeswalkers you
        // control": read as state-based actions find one with 0 loyalty. "Creatures you control can
        // boast twice": read of a creature whose boast ability was activated this turn.
        (
            PermanentRule::LethalDamageByPower
            | PermanentRule::SurvivesZeroLoyalty
            | PermanentRule::BoastTwice,
            Objects::All {
                zone: Zone::Battlefield,
                filter,
            },
        ) => {
            if !of_a_permanent(filter) {
                return Err(Unchecked::Filter);
            }
            Ok(if rule == PermanentRule::LethalDamageByPower {
                RuleKind::LethalByPower
            } else if rule == PermanentRule::SurvivesZeroLoyalty {
                RuleKind::SurvivesZeroLoyalty
            } else {
                RuleKind::BoastsTwice
            })
        }
        // Asked of the Equipment itself, as it is attached and while it is.
        (PermanentRule::AttachedOnlyTo(hosts), Objects::This) => {
            if of_a_permanent(*hosts) {
                Ok(RuleKind::AttachesOnlyTo)
            } else {
                Err(Unchecked::Filter)
            }
        }
        // Asked of the creature, as an Equipment is attached to it and while one is.
        (PermanentRule::CantBeEquipped, Objects::This) => Ok(RuleKind::CantBeEquipped),
        // Asked of a creature as it would be returned for a beam me up cost.
        (PermanentRule::CantBeBeamedUp, Objects::This | Objects::AttachedTo) => {
            Ok(RuleKind::CantBeBeamedUp)
        }
        // Asked of the planeswalker itself.
        (PermanentRule::AttackedByAtMost(_), Objects::This) => Ok(RuleKind::AttackersLimited),
        (PermanentRule::ActivateLoyaltyTwice, Objects::This) => Ok(RuleKind::ActivatesLoyaltyTwice),
        // "Planeswalkers you control": read of a planeswalker as its controller, who alone may
        // activate its loyalty abilities (see CR 606.3), would activate one.
        (
            PermanentRule::ActivateLoyaltyTwice,
            Objects::All {
                zone: Zone::Battlefield,
                filter: filter @ Filter::All(parts),
            },
        ) if parts.contains(&Filter::Whose(&Players::You)) => {
            if of_a_permanent(filter) {
                Ok(RuleKind::ActivatesLoyaltyTwice)
            } else {
                Err(Unchecked::Filter)
            }
        }
        (
            PermanentRule::CantGetCounters(_) | PermanentRule::CantGetAnyCounters,
            Objects::All {
                zone: Zone::Battlefield,
                filter,
            },
        ) => {
            if of_a_permanent(filter) {
                Ok(RuleKind::PermanentCantGetCounters)
            } else {
                Err(Unchecked::Filter)
            }
        }
        // "This creature can't have counters put on it.": asked of the permanent itself, as counters
        // are put on it and as it enters with them.
        (PermanentRule::CantGetAnyCounters, Objects::This) => {
            Ok(RuleKind::PermanentCantGetCounters)
        }
        (PermanentRule::CantGetAnyCounters, Objects::Target(_) | Objects::Those) => {
            Ok(RuleKind::PermanentCantGetAnyCounters)
        }
        (
            PermanentRule::ActivateAsThoughHasty
            | PermanentRule::AttackedByAtMost(_)
            | PermanentRule::ActivateLoyaltyTwice
            | PermanentRule::LethalDamageByPower
            | PermanentRule::SurvivesZeroLoyalty
            | PermanentRule::BoastTwice
            | PermanentRule::AttachedOnlyTo(_)
            | PermanentRule::CantBeEquipped
            | PermanentRule::CantBeBeamedUp
            | PermanentRule::CantGetCounters(_)
            | PermanentRule::CantGetAnyCounters,
            _,
        ) => Err(Unchecked::Rule),
    }
}
