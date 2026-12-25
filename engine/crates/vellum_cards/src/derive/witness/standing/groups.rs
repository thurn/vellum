//! Openings of a rule about every permanent a filter accepts (`Governed::group`), from a static
//! ability or started by an effect: "creatures without flying can't block this turn", "Goblin
//! creatures attack each combat if able", "blue creatures you control can't be blocked" and
//! "creatures with power 3 or greater don't untap during their controllers' untap steps".
//!
//! Each opening has one permanent that the filter accepts and as few of its neighbours do as
//! possible, or one that only a neighbour accepts, where the rule would show: as the one
//! creature that could block or attack, so that a player is asked or not, or tapped as its
//! controller's untap step begins.

use vellum_card::{
    Ability, AbilityKind, Behavior, CardDef, Effect, Filter, Governed, Group, Keywords, Players,
    Seat, TriggerEvent, Types,
};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Permanent};

use super::{bans, board, two_untapped_blockers};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN};
use crate::derive::recipe::Opening;
use crate::props;

pub(super) fn openings(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    let face = match place {
        Place::Battlefield(ix) => def.face(ix),
        _ => def.front(),
    };
    for (i, ability) in face.abilities.iter().enumerate() {
        let Ok(index) = u8::try_from(i) else {
            continue;
        };
        if ability.kind() == AbilityKind::Static {
            // `bans` has the openings of "creatures without flying can't attack".
            if let Some(rule) = ability.rule()
                && matches!(place, Place::Battlefield(_))
                && !matches!(rule.what, Governed::Attack { .. })
            {
                shown(def, rule.what, &|| vec![Opening::new(def, place, "")], out);
            }
            continue;
        }
        for what in started(ability) {
            shown(def, what, &|| resolved(def, place, ability, index), out);
        }
    }
}

/// The rules about a set of permanents that the effect of `ability` starts.
fn started(ability: &Ability) -> Vec<Governed> {
    // An effect that is one rule change is kept as the rule itself.
    if let Some(rule) = ability.rule() {
        return vec![rule.what];
    }
    let Behavior::Data(effect) = ability.body() else {
        return Vec::new();
    };
    let found = std::cell::RefCell::new(Vec::new());
    effect.any(&|instruction| {
        if let Effect::ChangeRule { rule, .. } = instruction
            && rule.what.started_group().is_some()
        {
            found.borrow_mut().push(rule.what);
        }
        false
    });
    found.into_inner()
}

/// The openings in which `ability` resolves on player 0's turn before attackers are declared, or
/// triggers as the source attacks.
fn resolved(def: &'static CardDef, place: Place, ability: &Ability, index: u8) -> Vec<Opening> {
    let attacks = ability
        .trigger()
        .is_some_and(|trigger| trigger.event == TriggerEvent::Attacks);
    if attacks && matches!(place, Place::Battlefield(_)) {
        vec![Opening::new(def, place, "attack with the source and")]
    } else {
        bans::resolving(def, place, ability, index)
    }
}

/// The openings that show `what`, each from one that `begin` gives.
fn shown(
    def: &'static CardDef,
    what: Governed,
    begin: &dyn Fn() -> Vec<Opening>,
    out: &mut Vec<Opening>,
) {
    let Some(Group { filter, .. }) = what.group() else {
        return;
    };
    let creature = Filter::Types(Types::CREATURE);
    let able = board::lacking(Keywords::DEFENDER);
    match what {
        Governed::UntapInUntapStep(_) => {
            for mut opening in begin() {
                let Some(found) = permanents(def, filter, &[]) else {
                    continue;
                };
                for (player, permanent) in found {
                    board::add(&mut opening, def, player, permanent.tapped());
                }
                opening.label = format!("{} tapped permanents", opening.label);
                opening.stimuli.extend([
                    Stimulus::PassUntil(LAST_TURN + 1, TurnStep::Upkeep),
                    Stimulus::Keep,
                ]);
                out.push(opening);
            }
        }
        Governed::Block(_) => {
            let theirs = Filter::Whose(&Players::EachOpponent);
            for (_, blocker) in permanents(def, filter, &[creature, theirs]).unwrap_or_default() {
                for mut opening in begin() {
                    opening.permanent(P0, props::VANILLA.card);
                    board::retain(&mut opening, P1, |p| !board::is_creature(p));
                    board::add(&mut opening, def, P1, blocker);
                    opening.label = format!("{} attack into {} alone", opening.label, blocker.card);
                    through_combat(&mut opening, P0);
                    out.push(opening);
                }
            }
        }
        Governed::BeBlocked(_) => {
            let mine = Filter::Whose(&Players::You);
            for (_, attacker) in
                permanents(def, filter, &[creature, mine, able]).unwrap_or_default()
            {
                for mut opening in begin() {
                    board::add(&mut opening, def, P0, attacker);
                    two_untapped_blockers(def, &mut opening);
                    opening.label = format!(
                        "{} attack two blockers with {}",
                        opening.label, attacker.card
                    );
                    through_combat(&mut opening, P0);
                    out.push(opening);
                }
            }
        }
        // A creature that must attack is offered with no way to end the declaration.
        Governed::MustAttack(_) | Governed::Attack { .. } => {
            for whose in [&Players::You, &Players::EachOpponent] {
                let wanted = [creature, Filter::Whose(whose), able];
                for (player, attacker) in permanents(def, filter, &wanted).unwrap_or_default() {
                    for mut opening in begin() {
                        board::retain(&mut opening, player, |p| {
                            p.card == def.name || !board::is_creature(p)
                        });
                        board::add(&mut opening, def, player, attacker);
                        opening.label = format!("{} let {} attack", opening.label, attacker.card);
                        through_combat(&mut opening, player);
                        out.push(opening);
                    }
                }
            }
        }
        _ => {}
    }
}

/// One permanent that `filter` accepts, and one for each neighbour that accepts it too, which only
/// that neighbour accepts. All of them meet each of `wanted`. A filter that asks for a counter has
/// the same permanent without the counter too.
fn permanents(def: &CardDef, filter: Filter, wanted: &[Filter]) -> Option<Vec<(Seat, Permanent)>> {
    let (filter, counter) = board::without_counter(filter);
    let partners = board::partners(def, filter, wanted)?;
    let (player, matching) = partners.matching;
    let mut found = vec![(player, matching)];
    if let Some(kind) = counter {
        found[0].1 = matching.counters(kind, 1);
        found.push((player, matching));
    }
    found.extend(partners.near);
    Some(found)
}

fn through_combat(opening: &mut Opening, player: Seat) {
    let turn = if player == P0 { TURN } else { LAST_TURN };
    opening.stimuli.extend([
        Stimulus::PassUntil(turn, TurnStep::EndOfCombat),
        Stimulus::Keep,
    ]);
}
