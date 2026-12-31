//! Which kind of rule change each requirement, restriction or permission about blocking is, and
//! how an attacker is blocked or assigns its combat damage (see [CR 509.1b], see [CR 509.1c]).
//!
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//!
//! Implements: none. Classifies combat rule changes described by card definitions.

use vellum_card::{BlockedBy, Governed, Keywords, Objects, Players, RuleChange, Zone};

use super::super::filters::of_a_permanent;
use super::super::{RuleKind, Unchecked};
use super::for_controller;

/// [`super::of_combat`] for a rule about blocking or of being blocked.
#[allow(
    clippy::too_many_lines,
    reason = "every combat rule change is classified explicitly"
)]
pub(super) fn of(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "the caller names every rule that comes here"
    )]
    match rule.what {
        // The combat requirements and restrictions are asked of the creature they are about,
        // so each is for "you" or for nobody, as "This creature can't block." is.
        // Or of the creature an effect names as it resolves ("all creatures able to block target
        // creature this turn do so"): the card table refuses a static ability about it, as for
        // `MustBeBlocked`.
        Governed::MustBlock(Objects::This | Objects::AttachedTo | Objects::Target(_)) => {
            for_controller(rule, RuleKind::MustBlock)
        }
        // Of the creature with the ability, or of the creature an effect names as it
        // resolves: the card table refuses a static ability about another ([`super::registration::named_by`]).
        Governed::MustBeBlocked(_) => for_controller(rule, RuleKind::MustBeBlocked),
        Governed::RequireBlock { blockers, .. } => {
            let Objects::All {
                zone: Zone::Battlefield,
                filter,
            } = blockers
            else {
                return Err(Unchecked::Rule);
            };
            if !of_a_permanent(*filter)
                || filter.needs_a_resolution()
                || filter.reads_source_power()
            {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::RequireBlock)
        }
        // Of the attacker with the ability, of the one that the permanent with it is attached to, of
        // the one a trigger is about, for which an effect starts it, or of one an effect targets. The filter is read of each
        // creature as blockers are declared.
        Governed::MustBlockBy {
            attackers:
                Objects::This | Objects::AttachedTo | Objects::TriggeredOn | Objects::Target(_),
            blockers,
        } => {
            if !of_a_permanent(*blockers)
                || blockers.needs_a_resolution()
                || blockers.reads_source_power()
            {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::MustBlockBy)
        }
        // Of a group too: "Blue creatures you control can't be blocked.", whose filter is read as
        // blockers are declared.
        what @ Governed::BeBlocked(_) => {
            if (what.group()).is_some_and(|group| !of_a_permanent(group.filter)) {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::BeBlocked)
        }
        // A target paired with the source is remembered at resolution. Other filters are read
        // as blockers are declared, without the resolution's targets or the source's power.
        Governed::BlockedBy {
            attackers: Objects::This,
            by,
        } if by.targeted_blocker().is_some() => for_controller(rule, RuleKind::BlockedBy),
        // Compared with the permanent that says it, so it is about a group of attackers: said of
        // one creature by itself it is `BlockedBy::LesserPower`.
        Governed::BlockedBy {
            attackers: Objects::This | Objects::AttachedTo | Objects::Target(_) | Objects::Those,
            by: BlockedBy::SourceLesserPower,
        }
        // A requirement of each attacker, which the declaration of blockers counts for the
        // creatures a rule names, not for those a filter accepts.
        | Governed::BlockedBy {
            attackers: Objects::All { .. } | Objects::Other(_),
            by: BlockedBy::ExactlyOneIfAble | BlockedBy::AtLeastIfAble(_),
        } => Err(Unchecked::Rule),
        // Only an effect on one creature remembers the player chosen.
        Governed::BlockedBy {
            attackers: Objects::All { .. } | Objects::Other(_),
            by,
        } if by.names_a_chosen_player() => Err(Unchecked::Rule),
        Governed::BlockedBy { by, .. } => {
            if by
                .filter()
                .is_some_and(|f| f.needs_a_resolution() || f.reads_source_power())
            {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::BlockedBy)
        }
        Governed::BlocksOnly {
            blockers,
            attackers,
        } => {
            // The blocker's own power is there to compare as blockers are declared. That of
            // another source is not.
            let own_power =
                blockers == Objects::This && *attackers == vellum_card::Filter::NO_STRONGER_THAN_THIS;
            // So is the toughness of the creature that the permanent with the ability is attached to.
            if blockers == Objects::AttachedTo
                && *attackers == vellum_card::Filter::WEAKER_THAN_BLOCKERS_TOUGHNESS
            {
                return for_controller(rule, RuleKind::BlocksOnly);
            }
            if attackers.needs_a_resolution()
                || (attackers.reads_source_power() && !own_power)
                || matches!(
                    blockers,
                    Objects::All { filter, .. }
                        if filter.needs_a_resolution() || filter.reads_source_power()
                )
            {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::BlocksOnly)
        }
        // Of the creature with the ability, of the one that the permanent with it is attached to,
        // or of the creatures a filter accepts.
        Governed::ReachAgainst(
            Objects::This
            | Objects::AttachedTo
            | Objects::All {
                zone: Zone::Battlefield,
                ..
            },
            attackers,
        ) => {
            let unread = |filter: &vellum_card::Filter| {
                filter.needs_a_resolution() || filter.reads_source_power()
            };
            if unread(attackers)
                || matches!(rule.what.about(), Some(Objects::All { filter, .. }) if unread(&filter))
            {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::ReachAgainst)
        }
        what @ (Governed::BlocksShadow(objects)
        | Governed::BlocksAsThoughShadow(objects)
        | Governed::BlockThoughTapped(objects)
        | Governed::BlockDespiteLandwalk(objects))
            if matches!(
                objects,
                Objects::This
                    | Objects::AttachedTo
                    | Objects::All {
                        zone: Zone::Battlefield,
                        ..
                    }
            ) =>
        {
            if let Objects::All { filter, .. } = objects
                && (filter.needs_a_resolution() || filter.reads_source_power())
            {
                return Err(Unchecked::Filter);
            }
            let kind = if let Governed::BlocksShadow(_) | Governed::BlocksAsThoughShadow(_) = what
            {
                RuleKind::BlocksShadow
            } else if let Governed::BlockThoughTapped(_) = what {
                RuleKind::BlockThoughTapped
            } else {
                RuleKind::BlocksDespiteLandwalk
            };
            for_controller(rule, kind)
        }
        // For the blockers of every player, of the landwalk abilities that are keywords.
        Governed::BlockDespite(walks) if rule.players == Players::EachPlayer => {
            if walks.is_empty() || !walks.minus(Keywords::ANY_LANDWALK).is_empty() {
                Err(Unchecked::Rule)
            } else {
                Ok(RuleKind::LandwalkIgnored)
            }
        }
        // Of the same creatures as `MustAttack`: "target creature blocks this turn if able",
        // "Enchanted creature ... blocks each combat if able."
        Governed::BlocksAnyIfAble(
            Objects::This | Objects::AttachedTo | Objects::Target(_) | Objects::Those,
        ) => for_controller(rule, RuleKind::BlocksAnyIfAble),
        // "Creatures your opponents control block this turn if able": the filter is read as blockers
        // are declared.
        what @ Governed::BlocksAnyIfAble(_) if let Some(group) = what.group() => {
            if !of_a_permanent(group.filter) {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::BlocksAnyIfAble)
        }
        Governed::AttackerChoosesBlocks if rule.players == Players::EachPlayer => {
            Ok(RuleKind::ChooseBlocks)
        }
        // A set of attackers is read as blockers are declared, and only every attacker is.
        what @ Governed::BlocksIfAble {
            attackers: Objects::All { .. },
            ..
        } if !what.blocks_every_attacker() => Err(Unchecked::Filter),
        Governed::BlocksByRandomPiles if rule.players == Players::EachPlayer => {
            Ok(RuleKind::BlocksByRandomPiles)
        }
        // Of a blocker and an attacker an effect names as it resolves, never of a static
        // ability's ([`super::number`]).
        Governed::BlocksIfAble { .. } => for_controller(rule, RuleKind::BlocksIfAble),
        // Of the creature with the ability or the one an effect names as it resolves, or of
        // the creatures a filter accepts ([`super::number`]).
        Governed::AssignsCombatDamage {
            creatures: Objects::All { filter, .. },
            ..
        } if filter.needs_a_resolution() || filter.reads_source_power() => Err(Unchecked::Filter),
        Governed::AssignsCombatDamage { .. } => for_controller(rule, RuleKind::AssignsCombatDamage),
        // Shapes of these rules that the combat declarations can't check.
        _ => Err(Unchecked::Rule),
    }
}
