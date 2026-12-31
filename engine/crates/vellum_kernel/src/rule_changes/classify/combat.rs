//! Which kind of rule change each ban on attacking or blocking, and each permission to block more
//! creatures, is.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{Governed, Group, Objects, Players, RuleChange, When, Zone};

use super::super::{
    RuleKind, Unchecked, combat, of_a_permanent, of_a_permanent_or_the_chosen_color, of_more_blocks,
};
use super::blocks;

#[allow(
    clippy::too_many_lines,
    reason = "every pair of change and time is classified explicitly"
)]
pub(super) fn of(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
    let for_controller = |kind| {
        matches!(rule.players, Players::You)
            .then_some(kind)
            .ok_or(Unchecked::Players)
    };
    let supported_players = matches!(
        rule.players,
        Players::You | Players::EachOpponent | Players::EachPlayer
    );
    match (rule.what, rule.when) {
        // Its controller declares the block (see CR 509.1a), so the change is asked of the
        // creature, or of the Aura or Equipment attached to it ("Enchanted creature can't
        // block."), or of the creature an effect names as it resolves ("Target creature
        // can't block this turn."), and is for "you" or for nobody.
        (
            Governed::Block(
                Objects::This
                | Objects::AttachedTo
                | Objects::Target(_)
                | Objects::Those
                | Objects::ExceptThose(Objects::Target(_)),
            ),
            When::Never,
        ) => for_controller(RuleKind::CantBlock),
        // "Creatures without flying can't block this turn": the filter is read, for the player
        // whose spell or ability said it or for the controller of the permanent that says it,
        // of each creature as blockers are declared. An amount in it is one that a resolved effect
        // counted as it began, which only such an effect may say (the definition check).
        (what @ Governed::Block(_), When::Never)
            if let Some(Group { filter, .. }) = what.group() =>
        {
            blocks::of_group(rule, filter)
        }
        // "The Aetherspark can't be attacked": asked of the planeswalker itself.
        (Governed::BeAttacked(Objects::This), When::Never) => {
            for_controller(RuleKind::CantBeAttacked)
        }
        // "Creatures can't attack a player unless that player cast a spell ...": read for each
        // defending player as attackers are declared.
        (Governed::PlayerBeAttacked, When::Never)
            if matches!(rule.players, vellum_card::Players::EachPlayer) =>
        {
            Ok(RuleKind::CantAttackYou)
        }
        // "They can't attack you or planeswalkers you control": of the player protected.
        (
            Governed::BeAttackedWithPlaneswalkers
            | Governed::PlayerBeAttacked
            | Governed::CantAttackMatchingPlaneswalkers { .. },
            When::Never,
        ) => {
            for_controller(RuleKind::PlayerCantBeAttacked)
        }
        (
            Governed::BlockAnyNumber(Objects::This | Objects::AttachedTo | Objects::Target(_)),
            When::AsUsual,
        ) => {
            for_controller(RuleKind::BlockAnyNumber)
        }
        (
            what @ (Governed::BlockAdditional(..) | Governed::BlockAdditionalAmount(..)),
            When::AsUsual,
        ) => of_more_blocks(what).and_then(for_controller),
        // Its controller declares the attack (see CR 508.1a), so the change is asked of the
        // creature, and is for "you" or for nobody.
        (
            Governed::Attack(
                Objects::This
                | Objects::Target(_)
                | Objects::Those
                | Objects::AttachedTo
                | Objects::TriggeredOn,
            )
            // "This creature can't attack or block.", "Enchanted creature ..." and "Target
            // creature ...": the table lists it with the bans on blocking too
            // (`RuleChanges::number`).
            | Governed::AttackOrBlock(
                Objects::This | Objects::AttachedTo | Objects::Target(_),
            ),
            When::Never,
        ) => for_controller(RuleKind::CantAttack),
        // "Creatures you control can't attack": the filter says whose creatures, read for
        // the controller of the permanent with the ability, so the change is for "you".
        (
            Governed::Attack(Objects::All {
                zone: Zone::Battlefield,
                ..
            }),
            When::Never,
        ) => combat::of_creatures_cant_attack(rule, supported_players),
        // "Each creature that's enchanted by an Aura you control can't attack you or
        // planeswalkers you control": the filter is read for the player protected.
        (
            Governed::AttackYouOrYourPlaneswalkers(Objects::All {
                zone: Zone::Battlefield,
                filter,
            })
            | Governed::AttackYouOrYourPermanents(Objects::All {
                zone: Zone::Battlefield,
                filter,
            })
            | Governed::AttackYou(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }),
            When::Never,
        ) => {
            // "Creatures of the chosen color without flying can't attack you" reads the choice of
            // the permanent that says it (see CR 607.2d).
            let chosen_color = matches!(rule.what, Governed::AttackYou(_))
                && of_a_permanent_or_the_chosen_color(filter);
            if !of_a_permanent(filter) && !chosen_color {
                return Err(Unchecked::Filter);
            }
            combat::of_creatures_cant_attack_you(rule)
        }
        // "Each of those creatures can't attack you ...": started on each with "you" beside it.
        // "Enchanted creature can't attack you ...": read of what the Aura is attached to.
        (
            Governed::AttackYouOrYourPlaneswalkers(
                Objects::Target(_) | Objects::Those | Objects::AttachedTo,
            )
            | Governed::AttackYouOrYourPermanents(Objects::Target(_) | Objects::Those)
            | Governed::AttackYou(Objects::AttachedTo)
            | Governed::AttackPlayersOrPlaneswalkers(
                Objects::This | Objects::Target(_) | Objects::Those,
                _,
            )
            | Governed::AttackItsOwner(Objects::This)
            | Governed::AttackItsOwnerOrPlaneswalkers(Objects::This)
            | Governed::CannotRepeatDefender
            // "You can't attack that player": of "you", whose creatures are kept from attacking.
            | Governed::AttackPlayer(_),
            When::Never,
        ) => for_controller(RuleKind::CantAttackYou),
        // A change said with another time, or of other creatures than a check finds it on.
        _ => Err(Unchecked::Rule),
    }
}
