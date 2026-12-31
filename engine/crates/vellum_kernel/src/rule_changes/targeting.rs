//! Which rule changes about being a target are checked: hexproof that stops nothing and ward that
//! doesn't trigger. And whether one is a ban on the loyalty abilities of permanents by card type.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{
    Colors, Filter, Governed, Objects, Players, RuleChange, Types, When, Words, Zone,
};

use super::{RuleKind, Unchecked, of_a_permanent};

/// The kind of `rule`, a ban on searching libraries, a restriction on what opponents' spells and
/// abilities make a player discard or sacrifice, another way to pay echo costs, another vote, the choice of every vote, a land put onto the
/// battlefield during cascade, blocking only
/// within a sector, or the mark of a player who ignores an effect.
pub(super) fn of_restriction_or_ignored(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
    let kind = match (rule.what, rule.when) {
        (Governed::CantSearchLibraryByOpponents, When::Never) => {
            RuleKind::CantSearchLibraryByOpponents
        }
        (Governed::CantCauseDiscardOrSacrifice | Governed::CantCauseSacrifice, When::Never) => {
            RuleKind::CantCauseDiscardOrSacrifice
        }
        // "Triggered abilities you control": of the player who controls the permanent.
        (Governed::ProtectTokensFromOwnTriggers, When::AsUsual) => {
            return if matches!(rule.players, Players::You) {
                Ok(RuleKind::ProtectsTokensFromOwnTriggers)
            } else {
                Err(Unchecked::Players)
            };
        }
        (Governed::SearchLibraries, When::Never) => RuleKind::CantSearchLibraries,
        // Started by an effect on the permanent that has to stay untapped.
        (
            Governed::AttackingDoesntTap {
                creatures:
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    },
                while_untapped: Objects::This,
            },
            When::AsUsual,
        ) if of_a_permanent(filter) => RuleKind::AttackingDoesntTap,
        (Governed::ControlSearchAndExileFound, When::AsUsual) => {
            RuleKind::ControlSearchAndExileFound
        }
        (Governed::BlockSameSector, When::AsUsual) => RuleKind::BlocksSameSector,
        (Governed::CycleCards, When::Never) => RuleKind::CantCycleCards,
        (Governed::MayVoteAgain | Governed::VotesAgain, When::AsUsual) => RuleKind::ExtraVotes,
        (Governed::ChooseVotes, When::AsUsual) => RuleKind::ChoosesVotes,
        (Governed::EchoCostZero, When::AsUsual) => RuleKind::EchoCostZero,
        (Governed::LandDuringCascade, When::AsUsual) => RuleKind::LandDuringCascade,
        // Of the permanent an effect marks, never of a static ability's
        // ([`super::number::named_by`]).
        (Governed::Ignored, When::AsUsual) => {
            return if matches!(rule.players, Players::You) {
                Ok(RuleKind::Ignored)
            } else {
                Err(Unchecked::Players)
            };
        }
        // Of the permanent whose effect a player may pay to end, as above.
        (Governed::EndedFor(_), When::AsUsual) if matches!(rule.players, Players::You) => {
            return Ok(RuleKind::EndedFor);
        }
        _ => return Err(Unchecked::Rule),
    };
    if matches!(
        rule.players,
        Players::You | Players::EachOpponent | Players::EachPlayer
    ) {
        Ok(kind)
    } else {
        Err(Unchecked::Players)
    }
}

/// Whether `filter` asks only for what a spell and an ability's source both have to read: colors,
/// card types and subtypes.
fn reads_qualities(filter: &Filter) -> bool {
    (filter.accepts_qualities((Colors::NONE, Types::NONE), &|_| false, &Words::NONE)).is_some()
}

/// The kind of `what`, a change to the hexproof, ward, or opponent-targeting rules of permanents
/// and graveyard cards.
pub(super) fn of_targeting(what: Governed, when: When) -> Result<RuleKind, Unchecked> {
    if let (Governed::IgnoreOpponentHexproof, When::AsUsual) = (what, when) {
        return Ok(RuleKind::IgnoresOpponentHexproof);
    }
    if let (Governed::IgnoreOpponentHexproofFor(filter), When::AsUsual) = (what, when) {
        return if of_a_permanent(filter) {
            Ok(RuleKind::IgnoresOpponentHexproof)
        } else {
            Err(Unchecked::Filter)
        };
    }
    if let (Governed::CantBeTargetedByOpponents(objects), When::Never) = (what, when) {
        // "This creature" and "enchanted creature" are one permanent, and ask nothing of it.
        return if matches!(
            objects,
            Objects::This | Objects::AttachedTo | Objects::Target(_)
        ) || of_battlefield_or_graveyard(objects)
        {
            Ok(RuleKind::CantBeTargeted)
        } else {
            Err(Unchecked::Filter)
        };
    }
    if let (Governed::CantBeTargetedByOnly(objects, _), When::Never) = (what, when) {
        return if objects == Objects::This || of_battlefield_or_graveyard(objects) {
            Ok(RuleKind::CantBeTargeted)
        } else {
            Err(Unchecked::Filter)
        };
    }
    if let (
        Governed::CantBeTargetedByOpponentsSpells {
            objects,
            spells: sources,
        }
        | Governed::CantBeTargetedBySpells {
            objects,
            spells: sources,
        }
        | Governed::CantBeTargetedByOpponentsAbilities { objects, sources }
        | Governed::TargetedBySource(objects, sources),
        When::Never,
    ) = (what, when)
    {
        // "Enchanted creature can't be the target of spells" asks nothing of the host.
        return if reads_qualities(&sources)
            && (matches!(objects, Objects::This | Objects::AttachedTo)
                || of_battlefield_or_graveyard(objects))
        {
            Ok(RuleKind::CantBeTargeted)
        } else {
            Err(Unchecked::Filter)
        };
    }
    if let (Governed::CantBeTargetedByAbilities { objects, sources }, When::Never) = (what, when) {
        return if reads_qualities(sources)
            && (matches!(objects, Objects::This | Objects::AttachedTo)
                || of_battlefield_or_graveyard(objects))
        {
            Ok(RuleKind::CantBeTargeted)
        } else {
            Err(Unchecked::Filter)
        };
    }
    let (kind, filter) = if let (
        Governed::IgnoreHexproof(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }),
        When::AsUsual,
    ) = (what, when)
    {
        (RuleKind::IgnoresHexproof, filter)
    } else if let (
        Governed::TriggerWard(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }),
        When::Never,
    ) = (what, when)
    {
        (RuleKind::WardNeverTriggers, filter)
    } else {
        return Err(Unchecked::Rule);
    };
    if of_a_permanent(filter) {
        Ok(kind)
    } else {
        Err(Unchecked::Filter)
    }
}

/// The kind of "[this] can be the target of spells and abilities controlled by [player] as though it
/// didn't have shroud": of the permanent with the ability, for one player settled as the effect
/// begins.
pub(super) fn of_shroud(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
    if !matches!(
        (rule.what, rule.when),
        (Governed::IgnoreShroud(Objects::This), When::AsUsual)
    ) {
        return Err(Unchecked::Rule);
    }
    matches!(rule.players, Players::Target(_) | Players::You)
        .then_some(RuleKind::IgnoresShroud)
        .ok_or(Unchecked::Players)
}

/// The kind of a ban on targeting `objects` with abilities: the permanent that says it, or
/// permanents that a filter accepts.
pub(super) fn of_abilities(objects: Objects, when: When) -> Result<RuleKind, Unchecked> {
    if when != When::Never {
        return Err(Unchecked::Rule);
    }
    let checked = if let Objects::All {
        zone: Zone::Battlefield,
        filter,
    } = objects
    {
        of_a_permanent(filter)
    } else {
        objects == Objects::This
    };
    checked
        .then_some(RuleKind::CantBeTargeted)
        .ok_or(Unchecked::Filter)
}

/// The kind of [`Governed::MustTarget`]: "must choose at least one [permanent] if able", of the
/// permanents a filter accepts. The filter is read of each as targets are chosen.
pub(super) fn of_requirement(objects: Objects, when: When) -> Result<RuleKind, Unchecked> {
    if when != When::AsUsual {
        return Err(Unchecked::Rule);
    }
    if let Objects::All {
        zone: Zone::Battlefield,
        filter,
    } = objects
        && of_a_permanent(filter)
    {
        Ok(RuleKind::MustTarget)
    } else {
        Err(Unchecked::Filter)
    }
}

fn of_battlefield_or_graveyard(objects: Objects) -> bool {
    if let Objects::All {
        zone: Zone::Battlefield | Zone::Graveyard,
        filter,
    } = objects
    {
        of_a_permanent(filter)
    } else if let Objects::And(one, other) = objects {
        of_battlefield_or_graveyard(*one) && of_battlefield_or_graveyard(*other)
    } else {
        false
    }
}

/// "Your opponents can't ... activate planeswalkers' loyalty abilities this turn.": the loyalty
/// abilities of every permanent with some card types, whose reader asks only for those.
pub(super) const fn bans_loyalty(what: Governed) -> bool {
    matches!(
        what,
        Governed::ActivateLoyaltyAbilities(Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(_),
        })
    )
}
