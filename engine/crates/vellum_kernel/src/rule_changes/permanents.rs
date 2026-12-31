//! Which rule changes about a group of permanents are checked, each of which [`PermanentRule`]
//! describes.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{Filter, Governed, Objects, PermanentRule, Players, RuleChange, Zone};

use super::{RuleKind, Unchecked, of_a_permanent};

/// The kind of a ban on transforming permanents, sacrificing them, turning them face up, enchanting
/// them or gaining control of them.
pub(super) fn of_a_ban(what: Governed) -> Result<RuleKind, Unchecked> {
    if let Governed::Transform(permanents) = what {
        of_transforming(permanents)
    } else if let Governed::BeSacrificed(permanents) = what {
        of_sacrificing(permanents)
    } else if let Governed::TurnFaceUp(permanents) = what {
        // "As long as enchanted creature is face down, it can't be turned face up" is asked of the
        // Aura on the permanent.
        if permanents == Objects::AttachedTo {
            Ok(RuleKind::CantTurnFaceUp)
        } else {
            of_a_group(permanents, RuleKind::CantTurnFaceUp)
        }
    } else if let Governed::BecomeEnchanted(permanents) = what {
        of_a_group(permanents, RuleKind::CantBeEnchanted)
    } else if let Governed::GainControl(permanents) = what {
        of_a_group(permanents, RuleKind::CantGainControl)
    } else {
        Err(Unchecked::Rule)
    }
}

/// `kind`, of the permanents on the battlefield that a filter accepts, read for the controller of the
/// one that says it.
fn of_a_group(permanents: Objects, kind: RuleKind) -> Result<RuleKind, Unchecked> {
    if let Objects::All {
        zone: Zone::Battlefield,
        filter,
    } = permanents
    {
        of_a_permanent(filter)
            .then_some(kind)
            .ok_or(Unchecked::Filter)
    } else {
        Err(Unchecked::Rule)
    }
}

/// The kind of "can't phase in": of the permanents a resolving effect names, or of every permanent,
/// which only a static ability says ("Permanents can't phase in.").
pub(super) fn of_phasing_in(permanents: Objects) -> Result<RuleKind, Unchecked> {
    if matches!(permanents, Objects::Target(_) | Objects::Those) || is_every_permanent(permanents) {
        Ok(RuleKind::CantPhaseIn)
    } else {
        Err(Unchecked::Rule)
    }
}

/// Whether `rule` keeps every permanent from phasing in ([`of_phasing_in`]). A resolving effect
/// would have to apply to permanents that phase out after it, which its entries can't name.
pub(super) fn holds_out_every_permanent(rule: &RuleChange) -> bool {
    matches!(rule.what, Governed::CantPhaseIn(permanents) if is_every_permanent(permanents))
}

fn is_every_permanent(permanents: Objects) -> bool {
    matches!(
        permanents,
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Any,
        }
    )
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

/// The kind of "can't be sacrificed": of the permanent that says it or whose resolving ability does
/// ("It can't be sacrificed this turn"), of the one that is attached to ("Equipped creature ... can't be sacrificed"), of those an effect has just acted on ("You can't
/// sacrifice those creatures this turn"), or of those on the battlefield a filter accepts, read for the controller of the one that says it ("You can't sacrifice Treasure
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
    } else if matches!(
        permanents,
        Objects::This | Objects::AttachedTo | Objects::Those
    ) {
        Ok(RuleKind::CantBeSacrificed)
    } else {
        Err(Unchecked::Rule)
    }
}

/// The kind of "you may activate the loyalty abilities of [permanents] any time you could cast an
/// instant": of the permanent that says it, or of those on the battlefield that "you" control and a
/// filter accepts ("Jace planeswalkers you control"). The filter says whose they are, because only
/// a permanent's controller may activate its loyalty abilities (see CR 606.3).
pub(super) fn of_loyalty_timing(permanents: Objects) -> Result<RuleKind, Unchecked> {
    if let Objects::All {
        zone: Zone::Battlefield,
        filter: filter @ Filter::All(parts),
    } = permanents
        && parts.contains(&Filter::Whose(&Players::You))
    {
        if of_a_permanent(filter) {
            Ok(RuleKind::LoyaltyAsInstant)
        } else {
            Err(Unchecked::Filter)
        }
    } else if permanents == Objects::This {
        Ok(RuleKind::LoyaltyAsInstant)
    } else {
        Err(Unchecked::Rule)
    }
}

/// The kind of a rule about permanents: each is asked where the rules can find what it is about.
#[allow(clippy::too_many_lines, reason = "one arm per kind of rule")]
pub(super) fn of_permanents(
    permanents: Objects,
    rule: PermanentRule,
) -> Result<RuleKind, Unchecked> {
    match (rule, permanents) {
        // "Creatures you control" and "other creatures you control": read as an ability of one would
        // be activated.
        (
            PermanentRule::ActivateAsThoughHasty,
            Objects::All {
                zone: Zone::Battlefield,
                filter,
            }
            | Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter,
            }),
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
                RuleKind::LethalDamage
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
        // Asked of the creature itself, as damage would destroy it.
        (PermanentRule::LethalDamageFromOneSource, Objects::This) => Ok(RuleKind::LethalDamage),
        // Asked of the creature, as an Equipment is attached to it and while one is.
        (PermanentRule::CantBeEquipped, Objects::This) => Ok(RuleKind::CantBeEquipped),
        // Asked of the permanent, as an Aura is attached to it and while one is.
        (PermanentRule::CantBeEnchanted, Objects::This) => Ok(RuleKind::TakesNoAura),
        // Asked of the Auras on the permanent, as another is attached to it and while one is.
        (PermanentRule::CantBeEnchantedByOthers, Objects::AttachedTo) => {
            Ok(RuleKind::CantBeEnchantedByOthers)
        }
        // Asked of a creature as it would be returned for a beam me up cost.
        (PermanentRule::CantBeBeamedUp, Objects::This | Objects::AttachedTo) => {
            Ok(RuleKind::CantBeBeamedUp)
        }
        // Asked of the permanent itself, as counters are put on it and by the state-based actions.
        (PermanentRule::CountersAtMost(..), Objects::This) => Ok(RuleKind::CountersAtMost),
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
        // "This creature can't have counters put on it." or "Enchanted creature can't have
        // counters put on it.": asked of the permanent itself, as counters are put on it and as
        // it enters with them.
        (PermanentRule::CantGetAnyCounters, Objects::This | Objects::AttachedTo) => {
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
            | PermanentRule::LethalDamageFromOneSource
            | PermanentRule::SurvivesZeroLoyalty
            | PermanentRule::BoastTwice
            | PermanentRule::AttachedOnlyTo(_)
            | PermanentRule::CantBeEquipped
            | PermanentRule::CantBeEnchanted
            | PermanentRule::CantBeEnchantedByOthers
            | PermanentRule::CantBeBeamedUp
            | PermanentRule::CantGetCounters(_)
            | PermanentRule::CountersAtMost(..)
            | PermanentRule::CantGetAnyCounters,
            _,
        ) => Err(Unchecked::Rule),
    }
}

/// Classifies [`vellum_card::Governed::RemoveCounters`] over `on`.
pub(super) fn remove_counters(on: Objects) -> Result<RuleKind, Unchecked> {
    if let Objects::All {
        zone: Zone::Battlefield,
        filter,
    } = on
    {
        if of_a_permanent(filter) {
            Ok(RuleKind::CantRemoveCounters)
        } else {
            Err(Unchecked::Filter)
        }
    } else if matches!(on, Objects::This | Objects::AttachedTo) {
        Ok(RuleKind::CantRemoveCounters)
    } else {
        Err(Unchecked::Rule)
    }
}
