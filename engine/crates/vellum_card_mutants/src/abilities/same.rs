//! Changes to an ability that no game can tell from the ability, whatever card has it. The
//! mutation check makes no mutant of these. [`super::super::super::EQUIVALENT`] lists the ones
//! that are the same only on one card.

use vellum_card::{
    Ability, AbilityKind, Amount, CastingOption, Condition, Effect, Face, Filter, Governed, Node,
    Objects, Players, Subject, TriggerEvent, When, Zone, ZoneSet,
};

use super::Kind;

/// Whether `changed`, a neighbour of `ability` of this kind and name, plays as `ability` does in
/// every game.
pub(super) fn same_play(
    ability: &Ability,
    changed: &Ability,
    kind: Kind,
    name: &str,
    face: Option<&Face>,
) -> bool {
    if names_itself_either_way(ability, changed) {
        return true;
    }
    match kind {
        Kind::FreeCast => ability.is_miracle() && name == "free: true",
        Kind::TriggerFrequency => limited_batch(ability, changed),
        Kind::RulePlayers => bans_the_same_attackers(ability, changed),
        Kind::CopyTargets => face.is_some_and(|face| copies_itself(ability) && !ever_targets(face)),
        Kind::TriggerCondition if name == "Objects::This" => {
            ability.trigger().is_some_and(|t| {
                t.event == TriggerEvent::Dies && matches!(t.subject, Subject::This)
            }) && matches!(
                (ability.condition(), changed.condition()),
                (
                    Some(Condition::Is(Objects::TriggeredOn, f1)),
                    Some(Condition::Is(Objects::This, f2))
                ) if f1 == f2
            )
        }
        _ => false,
    }
}

/// "When this creature dies, if it was a creature": the condition about the triggering permanent
/// changed to one about the source. Both are the one departed permanent, and each is read as it
/// last existed on the battlefield (see CR 608.2h).
fn names_itself_either_way(ability: &Ability, changed: &Ability) -> bool {
    let dies = ability
        .trigger()
        .is_some_and(|t| t.event == TriggerEvent::Dies && matches!(t.subject, Subject::This));
    dies && matches!(
        (ability.condition(), changed.condition()),
        (
            Some(Condition::Is(Objects::TriggeredOn, Filter::Types(was))),
            Some(Condition::Is(Objects::This, Filter::Types(is))),
        ) if was == is
    )
}

/// "Whenever one or more creatures die, [effect]. This ability triggers only once each turn."
/// changed to "whenever a creature dies". The first of several deaths uses up the turn's one
/// trigger, so both make one trigger for the same event. They differ only for an effect or a
/// condition that reads which objects caused the trigger, or how many did.
fn limited_batch(ability: &Ability, changed: &Ability) -> bool {
    let batched = |a: &Ability| a.trigger().is_some_and(|t| t.batched);
    ability.is_once_each_turn() && batched(ability) && !batched(changed) && !reads_event(ability)
}

/// Whether any part of `ability` names the objects, the player or the number of its event.
fn reads_event(ability: &Ability) -> bool {
    let mut reads = false;
    ability.walk(&mut |node| {
        reads |= matches!(
            node,
            Node::Objects(Objects::Those | Objects::TriggeredOn | Objects::TriggeredOnIn(_))
                | Node::Players(Players::ThatPlayer)
                | Node::Amount(Amount::ThatMany | Amount::Carried)
        );
    });
    reads
}

/// Whether `ability` works on the stack and copies the spell it is on, as storm does. That
/// "you may choose new targets" for the copies means nothing when the spell has no target to
/// change (see CR 707.10c).
fn copies_itself(ability: &Ability) -> bool {
    ability.zones() == ZoneSet::STACK
        && ability.data_effects().any(|effect| {
            effect.any(&|e| {
                matches!(
                    e,
                    Effect::CopySpell {
                        spells: Objects::This,
                        ..
                    }
                )
            })
        })
}

/// Whether a spell with this face can have a target. A bestowed one gets its target from the
/// casting option.
fn ever_targets(face: &Face) -> bool {
    face.casting
        .iter()
        .any(|option| matches!(option, CastingOption::Bestow { .. }))
        || face
            .abilities
            .iter()
            .filter(|a| a.kind() == AbilityKind::Spell)
            .any(|a| !a.targets().is_empty() || a.modes().is_some())
}

/// Whether two static attack bans stop the same creatures. "Creatures without flying can't
/// attack" bans the creatures its filter accepts, whoever controls them, so it is written for
/// "you". Written for each player, it bans each player's creatures that the filter accepts,
/// which are the same creatures when the filter asks nothing about who "you" are ([CR 508.1c]):
/// "The active player checks each creature they control to see whether it's affected by any
/// restrictions".
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
fn bans_the_same_attackers(ability: &Ability, changed: &Ability) -> bool {
    let (Some(rule), Some(other)) = (ability.rule(), changed.rule()) else {
        return false;
    };
    let Governed::Attack(Objects::All {
        zone: Zone::Battlefield,
        filter,
        ..
    }) = rule.what
    else {
        return false;
    };
    ability.kind() == AbilityKind::Static
        && rule.when == When::Never
        && other.when == When::Never
        && other.what == rule.what
        && rule.players == Players::You
        && other.players == Players::EachPlayer
        && reads_no_player(&filter)
}

/// Whether `filter` asks only about the creature itself. A filter this doesn't know may ask who
/// "you" are, so its mutant stays.
fn reads_no_player(filter: &Filter) -> bool {
    match filter {
        Filter::Any | Filter::Types(_) | Filter::Keywords(_) => true,
        Filter::Not(inner) => reads_no_player(inner),
        Filter::All(parts) => parts.iter().all(reads_no_player),
        _ => false,
    }
}
