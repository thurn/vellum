//! Which kind of rule change each requirement, restriction or permission about attacking is
//! (see [CR 508.1c], see [CR 508.1d]).
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Classifies combat rule changes described by card definitions.

use vellum_card::{Filter, Governed, Node, Objects, Players, RuleChange, Zone};

use super::super::filters::{
    of_a_permanent, of_a_permanent_or_its_makers, of_a_permanent_or_the_chosen_type,
};
use super::super::{RuleKind, Unchecked};
use super::for_controller;

/// [`super::of_combat`] for a rule about attacking.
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
        Governed::AttackDespiteDefender(objects) => {
            if let Objects::All { filter, .. } = objects
                && (filter.needs_a_resolution() || filter.reads_source_power())
            {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::IgnoresDefender)
        }
        Governed::AttackAsThoughHasty {
            creatures,
            defenders,
        } => {
            if let Objects::All { filter, .. } = creatures
                && (filter.needs_a_resolution() || filter.reads_source_power())
            {
                return Err(Unchecked::Filter);
            }
            if defenders.is_some_and(|players| players != Players::EachOpponent) {
                return Err(Unchecked::Players);
            }
            for_controller(rule, RuleKind::AttacksAsThoughHasty)
        }
        Governed::AttackDespiteDefenderAgainst(players) => {
            if players != Players::DefendingPlayer && players.needs_a_resolution() {
                return Err(Unchecked::Players);
            }
            for_controller(rule, RuleKind::IgnoresDefenderAgainst)
        }
        // Of the creature with the ability, of the one that is enchanted or equipped by the
        // permanent with it ("Enchanted creature attacks each combat if able."), or of the
        // creatures an effect names as it resolves ("target creature attacks this turn if able",
        // "that token attacks this combat if able"): the card table refuses a static ability
        // about another, as for `MustBeBlocked`.
        // "During that player's next turn, the chosen creatures attack if able": the player is the
        // one whose turn the effect waits for.
        Governed::MustAttack(Objects::Those) if matches!(rule.players, Players::Target(_)) => {
            Ok(RuleKind::MustAttack)
        }
        Governed::MustAttack(
            Objects::This | Objects::AttachedTo | Objects::Target(_) | Objects::Those,
        ) => for_controller(rule, RuleKind::MustAttack),
        // "Goblin creatures attack each combat if able.": the filter is read as attackers are
        // declared.
        // "Creatures of the creature type of your choice attack this turn if able": the type is
        // kept with the rule as the effect begins.
        what @ Governed::MustAttack(_) if let Some(group) = what.group() => {
            if !of_a_permanent_or_the_chosen_type(group.filter) {
                return Err(Unchecked::Filter);
            }
            // "Creatures target opponent controls attack this turn if able": the filter's "you" is
            // the player the effect began for, whom a static ability can't name
            // ([`super::number`]).
            if matches!(rule.players, Players::Target(_)) {
                return Ok(RuleKind::MustAttack);
            }
            for_controller(rule, RuleKind::MustAttack)
        }
        // A requirement to attack some players, which the requirements to attack count with the
        // others. Of the creatures an effect names as it resolves, never of a static ability's
        // ([`super::number`]), and of players read for the creature's owner. "You" is the player who
        // controls the effect ("Target creature an opponent controls attacks you this turn if
        // able."), whom the effect keeps as it keeps "that player", a target and a chosen one.
        Governed::AttacksPlayerIfAble(_)
            if matches!(
                rule.players,
                Players::You
                    | Players::EachOpponent
                    | Players::EachPlayer
                    | Players::ThatPlayer
                    | Players::Chosen
                    | Players::Target(_)
            ) =>
        {
            Ok(RuleKind::MustAttack)
        }
        // "This creature attacks a player you noted ... each combat if able": the one static
        // requirement to attack players, read from what the setup noted.
        Governed::AttacksPlayerIfAble(Objects::This)
            if matches!(rule.players, Players::NotedInDraft(_)) =>
        {
            Ok(RuleKind::MustAttack)
        }
        // "All creatures attack enchanted creature's controller each combat if able.": of the
        // creatures a filter accepts as attackers are declared, and of the player who controls
        // what the permanent with the ability is attached to then.
        Governed::AttacksPlayerIfAble(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) if matches!(rule.players, Players::ControllerOf(Objects::AttachedTo)) => {
            if of_a_permanent(filter) {
                Ok(RuleKind::AttacksHostsController)
            } else {
                Err(Unchecked::Filter)
            }
        }
        Governed::AttacksPlayerIfAble(_) => Err(Unchecked::Players),
        // Of a creature an effect names as it resolves and the permanent it must attack, never of a
        // static ability's ([`super::number`]).
        Governed::AttacksPermanentIfAble(
            Objects::Target(_) | Objects::Those,
            Objects::This | Objects::Target(_),
        ) => for_controller(rule, RuleKind::AttacksPermanent),
        // Of the creatures of the players an effect names as it resolves, never of a static
        // ability's ([`super::number`]).
        // The permanent is the source, or the player to attack is the one who controls the effect
        // or the other of the two it names.
        Governed::PlayersCreaturesAttackPermanentIfAble(Objects::This)
        | Governed::PlayersCreaturesAttackYouIfAble
        | Governed::AttackEachOther
            if matches!(rule.players, Players::Target(_)) =>
        {
            Ok(RuleKind::AttacksPermanent)
        }
        // Of the creatures on the battlefield as attackers are declared, so the filter reads
        // nothing of the resolution that started it.
        Governed::AttacksOthersIfAble(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) => {
            if !of_a_permanent(filter) {
                return Err(Unchecked::Filter);
            }
            for_controller(rule, RuleKind::AttacksOthers)
        }
        // Of the declaration of each opponent as a whole, read of the permanents that say it.
        what @ (Governed::MustAttackYouOrPlaneswalkers
        | Governed::AtLeastOneAttacker
        | Governed::AllAttackIfAnyDoes) => {
            if matches!(rule.players, Players::EachOpponent) {
                Ok(if let Governed::AllAttackIfAnyDoes = what {
                    RuleKind::AllAttackIfAnyDoes
                } else {
                    RuleKind::MustAttackYouOrPlaneswalkers
                })
            } else {
                Err(Unchecked::Players)
            }
        }
        // Of the creatures of whoever declares attackers that the filter accepts, read of the
        // permanents that say it.
        Governed::AllAttackIfAnyMatchingDoes(filter) => {
            if !of_a_permanent(filter) {
                Err(Unchecked::Filter)
            } else if matches!(rule.players, Players::EachPlayer) {
                Ok(RuleKind::AllAttackIfAnyDoes)
            } else {
                Err(Unchecked::Players)
            }
        }
        // Of the creature with the ability, about every creature of its controller.
        Governed::AllAttackIfThisDoes => for_controller(rule, RuleKind::AllAttackIfThisDoes),
        // Of the creature with the ability, or of the one that the permanent with it is attached to.
        Governed::AttacksIfOthersAttack(Objects::This | Objects::AttachedTo) => {
            for_controller(rule, RuleKind::AttacksIfOthersAttack)
        }
        // Of the creature an effect goads, never of a static ability's ([`super::registration::named_by`]).
        Governed::Goaded => for_controller(rule, RuleKind::Goaded),
        // Of the creatures a filter accepts as attackers are declared, or of those that a static
        // ability is about or an effect names. A filter that asks which creatures are goaded would
        // read itself.
        what @ Governed::GoadedMatching(objects) => match what.group() {
            Some(group)
                if !of_a_permanent_or_its_makers(group.filter)
                    || asks_who_is_goaded(&group.filter) =>
            {
                Err(Unchecked::Filter)
            }
            None if !goads_these(objects) => Err(Unchecked::Rule),
            _ => for_controller(rule, RuleKind::Goaded),
        },
        // Of the attackers of any player, against the controller of the permanent that says it.
        Governed::AttackLimitAgainst(Players::You, _)
            if matches!(rule.players, Players::EachPlayer) =>
        {
            Ok(RuleKind::PlayerAttackersLimited)
        }
        // Of the creatures of the players it is for, as each player's attackers are declared.
        Governed::AttackNearest(_) => {
            if matches!(
                rule.players,
                Players::You | Players::EachOpponent | Players::EachPlayer
            ) {
                Ok(RuleKind::CantAttackYou)
            } else {
                Err(Unchecked::Players)
            }
        }
        // Of the creature with the ability, and of the opponents of its controller who have the
        // most life as attackers are declared.
        Governed::AttackHighestLifeOpponent => {
            for_controller(rule, RuleKind::AttacksHostsController)
        }
        // Shapes of these rules that the combat declarations can't check.
        _ => Err(Unchecked::Rule),
    }
}

/// Whether `objects` are creatures that [`Governed::GoadedMatching`] may be about besides a group:
/// the permanent with the ability, the one it is attached to, or what an effect names as it
/// resolves.
fn goads_these(objects: Objects) -> bool {
    if let Objects::And(one, other) = objects {
        goads_these(*one) && goads_these(*other)
    } else {
        matches!(
            objects,
            Objects::This | Objects::AttachedTo | Objects::Target(_) | Objects::Those
        )
    }
}

/// Whether `filter` asks which creatures are goaded.
fn asks_who_is_goaded(filter: &Filter) -> bool {
    let mut asks = false;
    filter.walk(&mut |node| asks |= matches!(node, Node::Filter(Filter::Goaded)));
    asks
}
