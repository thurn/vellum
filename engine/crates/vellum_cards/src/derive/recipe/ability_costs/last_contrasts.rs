//! Openings played after every other one, so that no earlier scenario's number changes:
//! - a spell aimed at a permanent with ward whose controller can pay the ward cost exactly, and
//!   one whose controller is one mana short;
//! - an ability activated only "if you gained life this turn", with that much life gained and
//!   one less;
//! - a spell or ability that targets an "attacking or blocking" creature, aimed at a blocker.

use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, Comparison, Condition, Filter, ManaCost, Node, Players,
    Span, Tally, TargetKind, Types, Zone,
};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, P1};

use super::super::Opening;
use super::super::opening::{lands_for_mana_spent, source_name};
use super::contrasts::{ActivatedCondition, append_condition_openings};
use super::targeted::one_short_lands;
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN, partners};
use crate::{CARDS, names, props};

pub(in crate::derive) fn last_activation_cost_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    append_ward_openings(def, &mut openings);
    append_condition_openings(def, gained_life, &mut openings);
    append_blocker_openings(def, &mut openings);
    openings
}

/// The opponent casts Lightning Bolt at the source with the lands for the spell and the ward
/// cost and no more, and again with one land fewer. A ward that costs one more is not paid in
/// the first, and one that costs one less is paid in the second.
fn append_ward_openings(def: &'static CardDef, openings: &mut Vec<Opening>) {
    if def.name == names::LIGHTNING_BOLT {
        return;
    }
    append_ward_openings_with(def, names::LIGHTNING_BOLT, openings);
}

/// As [`append_ward_openings`] for a source that Lightning Bolt can't target, such as an
/// enchantment, with a spell that returns any nonland permanent to its owner's hand.
pub(in crate::derive) fn noncreature_ward_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    let bolted = Types::CREATURE.union(Types::PLANESWALKER);
    if def.name != props::REMOVAL.card && !def.front().types.intersects(bolted.union(Types::LAND)) {
        append_ward_openings_with(def, props::REMOVAL.card, &mut openings);
    }
    openings
}

fn append_ward_openings_with(
    def: &'static CardDef,
    aimed: &'static str,
    openings: &mut Vec<Opening>,
) {
    let Some(aimed) = CARDS.get(aimed) else {
        return;
    };
    let Some(spell) = lands_for_mana_spent(aimed.front().cost, ManaCost::NONE) else {
        return;
    };
    for place in Place::of(def) {
        let Place::Battlefield(face) = place else {
            continue;
        };
        for (index, ability) in def.face(face).abilities.iter().enumerate() {
            let Some(ward) = ability.ward_cost() else {
                continue;
            };
            let price = ManaCost { x: 0, ..ward.mana };
            if price.generic == 0 {
                continue;
            }
            let boards = [
                ("exactly", lands_for_mana_spent(price, ManaCost::NONE)),
                ("one mana short of", one_short_lands(price)),
            ];
            for (words, lands) in boards {
                let Some(lands) = lands else {
                    continue;
                };
                let mut out = Opening::new(
                    def,
                    place,
                    format!("target the source with {words} the ward cost of ability {index}"),
                );
                let theirs = &mut out.start.setup.players[P1.index()];
                theirs.permanents = Vec::leak(
                    theirs
                        .permanents
                        .iter()
                        .filter(|p| {
                            CARDS
                                .get(p.card)
                                .is_some_and(|c| !c.front().types.contains(Types::LAND))
                        })
                        .chain(&spell)
                        .chain(&lands)
                        .copied()
                        .collect(),
                );
                out.own_turn(P1);
                out.cast(def, P1, aimed.name);
                out.aim(P1, source_name(def, place));
                out.stimuli.push(Stimulus::Keep);
                openings.push(out);
            }
        }
    }
}

/// "Activate only if you gained life this turn", or gained at least some amount.
fn gained_life(condition: &Condition) -> Option<ActivatedCondition> {
    match *condition {
        Condition::Compare(
            Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(n),
        ) if n > 0 => Some(ActivatedCondition::LifeGained(n)),
        _ => None,
    }
}

/// A creature blocks, and the spell or ability targets it. The openings that target an attacker
/// never show that a card saying "attacking or blocking" reaches a blocker. Player 1 blocks,
/// unless the source is a creature: it could attack and be tapped for its own `{T}`, so then
/// player 0 blocks beside it.
fn append_blocker_openings(def: &'static CardDef, openings: &mut Vec<Opening>) {
    if def.name == names::INDOMITABLE_ANCIENTS {
        return;
    }
    for place in Place::of(def) {
        let (face, zone) = match place {
            Place::Hand => (def.front(), Zone::Hand),
            Place::Battlefield(f) => (def.face(f), Zone::Battlefield),
            _ => continue,
        };
        for (index, ability) in face.abilities.iter().enumerate() {
            let Ok(index) = u8::try_from(index) else {
                continue;
            };
            let action = match (place, ability.kind()) {
                (Place::Hand, AbilityKind::Spell) => Action::cast(P0, def.name),
                (_, AbilityKind::Activated) if ability.zones().contains(zone) => {
                    Action::activate(P0, source_name(def, place), index)
                }
                _ => continue,
            };
            let defends = zone == Zone::Battlefield && face.types.contains(Types::CREATURE);
            let (attacker, defender, turn) = if defends {
                (P1, P0, LAST_TURN)
            } else {
                (P0, P1, TURN)
            };
            let Some(blocker) = attacking_or_blocking_target(ability)
                .and_then(|filter| partners::blocker(def, defender, filter))
            else {
                continue;
            };
            let mut out =
                Opening::new(def, place, format!("target a blocker with ability {index}"));
            // The opponent has no other creature, so one creature attacks and one blocks.
            out.start.setup.players[P1.index()].permanents = &[];
            out.permanent(attacker, names::INDOMITABLE_ANCIENTS);
            out.admit(def, names::INDOMITABLE_ANCIENTS);
            let theirs = &mut out.start.setup.players[defender.index()];
            theirs.permanents = Vec::leak([theirs.permanents, &[blocker]].concat());
            out.admit(def, blocker.card);
            out.stimuli.extend([
                Stimulus::PassUntil(turn, TurnStep::DeclareBlockers),
                Stimulus::PassPriorityTo(P0),
                Stimulus::Try(action),
            ]);
            out.aim(P0, blocker.card);
            out.stimuli.push(Stimulus::Keep);
            openings.push(out);
        }
    }
}

/// The filter of the ability's one target, if it names both attacking and blocking creatures.
fn attacking_or_blocking_target(ability: &Ability) -> Option<Filter> {
    let [target] = ability.targets() else {
        return None;
    };
    let (mut attacking, mut blocking) = (false, false);
    target.filter.walk(&mut |node| match node {
        Node::Filter(Filter::Attacking) => attacking = true,
        Node::Filter(Filter::Blocking) => blocking = true,
        _ => {}
    });
    (target.kind == TargetKind::Permanent && attacking && blocking).then_some(target.filter)
}
