//! How an opening makes one ability of a card resolve: what pays for it, and what brings about
//! the event it waits for.

use vellum_card::{
    Ability, AbilityKind, CardDef, Condition, CostAction, CostPart, Filter, Measure, Players,
    Subject, Subtype, TriggerEvent, TurnPoint, TurnStep, Types, Words, Zone,
};
use vellum_scenario::{Action, P0, P1};

use super::apart::{IN_PLAY, bare, place_of, play};
use super::sequences::{add_mana_lands, find_safe_permanent};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN, partners};
use crate::derive::recipe::{Opening, cast_partner, matches, players};
use crate::{CARDS, names, props};

/// The creature an Aura or an Equipment is attached to.
pub(super) const WEARER: &str = props::GREEN_CREATURE.card;

pub(super) fn is_aura(def: &CardDef) -> bool {
    def.front()
        .subtypes
        .read(&Words::NONE)
        .contains(Subtype::Aura)
}

/// Whether `ability` is activated from its owner's hand and nowhere else, as typecycling is.
pub(super) fn from_hand(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Activated
        && ability.zones().contains(Zone::Hand)
        && !ability.zones().contains(Zone::Battlefield)
}

/// An opening with only lands and, where it starts in play, the source, from which [`reach`]
/// can make `ability` resolve.
pub(super) fn opening_for(
    def: &'static CardDef,
    ability: &Ability,
    label: impl Into<String>,
) -> Opening {
    let place = if from_hand(ability) || is_aura(def) {
        Place::Hand
    } else {
        place_of(ability)
    };
    bare(def, place, label)
}

/// Whether the names of player 0's or player 1's permanents in `opening` include `card`.
pub(super) fn present(opening: &Opening, card: &str) -> bool {
    (opening.start.setup.players.iter())
        .flat_map(|player| player.permanents)
        .any(|p| p.card == card)
}

/// A creature or other permanent of player 0's that `filter` accepts and whose name nothing in
/// `opening` has.
fn new_permanent(def: &CardDef, opening: &Opening, filter: Filter) -> Option<&'static str> {
    find_safe_permanent(def, |c| {
        !present(opening, c.name) && matches(filter, c, P0, Zone::Battlefield)
    })
}

/// Give player 0 what the parts of an activation cost choose: permanents to sacrifice, of
/// different names, and cards in a graveyard to exile. False when a part needs something else.
fn pay_parts(def: &'static CardDef, ability: &Ability, opening: &mut Opening) -> bool {
    for part in ability.cost().parts() {
        let CostPart::Chosen(action, chosen) = part else {
            continue;
        };
        let Measure::Count(count) = chosen.measure else {
            return false;
        };
        for _ in 0..count {
            match (action, chosen.zone) {
                (CostAction::Sacrifice, Zone::Battlefield) => {
                    let Some(card) = new_permanent(def, opening, chosen.filter) else {
                        return false;
                    };
                    opening.permanent(P0, card);
                    opening.admit(def, card);
                }
                (CostAction::Exile, Zone::Graveyard) => {
                    let Some(card) = crate::derive::partner_cards().iter().find(|c| {
                        c.name != def.name
                            && c.faces.len() == 1
                            && matches(chosen.filter, c, P0, Zone::Graveyard)
                    }) else {
                        return false;
                    };
                    let setup = &mut opening.start.setup.players[P0.index()];
                    setup.graveyard = Vec::leak([setup.graveyard, &[card.name]].concat());
                    opening.admit(def, card.name);
                }
                _ => return false,
            }
        }
    }
    true
}

/// The step an "activate only during your [step]" condition names, before the main phase.
fn only_in_early_step(ability: &Ability) -> Option<TurnStep> {
    match ability.condition() {
        Some(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::Step(step),
        }) if step < TurnStep::PrecombatMain => Some(step),
        _ => None,
    }
}

/// Add what ability `i` of `def` needs before it is used: what its cost takes, and the step it
/// waits for. [`reach`] then uses it, and an opening may act in between. False when nothing
/// here can use such an ability.
pub(super) fn prepare(def: &'static CardDef, ability: &Ability, opening: &mut Opening) -> bool {
    if ability.kind() != AbilityKind::Activated {
        return true;
    }
    if let Some(step) = only_in_early_step(ability) {
        opening.start = opening.start.at(TURN - 1, P1, TurnStep::End);
        opening.stimuli = vec![Stimulus::PassUntil(TURN, step)];
    }
    pay_parts(def, ability, opening)
}

/// Have the land `def` destroyed by Strip Mine, or an artifact sacrificed to its own activated
/// ability, or any other permanent destroyed as [`play`] does.
fn put_in_graveyard(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    opening: &mut Opening,
) -> bool {
    let face = def.front();
    let sacrifices = |a: &Ability| {
        a.kind() == AbilityKind::Activated
            && a.targets().is_empty()
            && (a.cost().parts().iter())
                .any(|part| matches!(part, CostPart::This(CostAction::Sacrifice)))
    };
    if let Some(own) = face.abilities.iter().position(sacrifices)
        && let Ok(own) = u8::try_from(own)
    {
        add_mana_lands(opening, P0, face.abilities[usize::from(own)].cost().mana);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, def.name, own)));
        return true;
    }
    if face.types.contains(Types::LAND) && def.name != names::STRIP_MINE {
        opening.permanent(P0, names::STRIP_MINE);
        opening.admit(def, names::STRIP_MINE);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, names::STRIP_MINE, 1)));
        opening.aim(P0, def.name);
        return true;
    }
    let destroyed = Types::CREATURE
        .union(Types::ENCHANTMENT)
        .union(Types::PLANESWALKER);
    face.types.intersects(destroyed) && play(def, i, ability, opening)
}

/// Enchant [`WEARER`] with the Aura `def`, and bring about the event ability `ability` waits
/// for: the Aura leaves, or the creature hits a player.
fn through_aura(def: &'static CardDef, ability: &Ability, opening: &mut Opening) -> bool {
    let Some(trigger) = ability.trigger() else {
        return false;
    };
    match (trigger.event, trigger.subject) {
        (TriggerEvent::Dies, Subject::This) => {
            opening.permanent(P0, names::PLAINS);
            opening.permanent(P0, names::PLAINS);
            opening.cast(def, P0, names::GET_LOST);
            opening.aim(P0, def.name);
        }
        (TriggerEvent::DealsDamage { .. }, Subject::AttachedTo) => {
            opening
                .stimuli
                .push(Stimulus::PassUntil(TURN, TurnStep::EndOfCombat));
        }
        (TriggerEvent::Step(step), _) if players(trigger.whose).contains(&P0) => {
            opening.stimuli.push(Stimulus::PassUntil(TURN + 2, step));
        }
        _ => return false,
    }
    true
}

/// Add what makes ability `i` of `def` resolve, after [`prepare`]. False when nothing here
/// can. An Aura is already on the battlefield.
pub(super) fn reach(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    opening: &mut Opening,
) -> bool {
    if is_aura(def) && ability.kind() == AbilityKind::Triggered {
        return through_aura(def, ability, opening);
    }
    if from_hand(ability) {
        let Ok(index) = u8::try_from(i) else {
            return false;
        };
        add_mana_lands(opening, P0, ability.cost().mana);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, def.name, index)));
        return true;
    }
    let Some(trigger) = ability.trigger().filter(|t| !t.delayed) else {
        return play(def, i, ability, opening);
    };
    match (trigger.event, trigger.subject) {
        (TriggerEvent::Dies | TriggerEvent::Leaves, Subject::This) => {
            put_in_graveyard(def, i, ability, opening)
        }
        (TriggerEvent::Blocks { .. }, Subject::This) => {
            // Starting in the opponent's turn asks for no attack on the way.
            opening.start = (opening.start).at(LAST_TURN, P1, TurnStep::PrecombatMain);
            opening.permanent(P1, WEARER);
            opening.admit(def, WEARER);
            opening
                .stimuli
                .push(Stimulus::PassUntil(LAST_TURN, TurnStep::EndOfCombat));
            true
        }
        (
            event @ (TriggerEvent::Enters | TriggerEvent::Casts),
            Subject::A(filter) | Subject::Another(filter),
        ) if players(trigger.whose).contains(&P0) => {
            let zone = if event == TriggerEvent::Casts {
                Zone::Stack
            } else {
                Zone::Battlefield
            };
            let Some(partner) = cast_partner(def, P0, filter, zone) else {
                return false;
            };
            let Some(card) = CARDS.get(partner) else {
                return false;
            };
            add_mana_lands(opening, P0, card.front().cost);
            opening.cast(def, P0, partner);
            true
        }
        _ => play(def, i, ability, opening),
    }
}

/// Put [`WEARER`] on player 0's side and attach the Aura or Equipment `def` to it.
pub(super) fn wear(def: &'static CardDef, opening: &mut Opening) -> bool {
    opening.permanent(P0, WEARER);
    opening.admit(def, WEARER);
    if is_aura(def) {
        add_mana_lands(opening, P0, def.front().cost);
        opening.cast(def, P0, def.name);
    } else {
        let Some(equip) = super::equip_ability(def.front()) else {
            return false;
        };
        let cost = def.front().abilities[usize::from(equip)].cost().mana;
        add_mana_lands(opening, P0, cost);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, def.name, equip)));
    }
    opening.aim(P0, WEARER);
    true
}

/// The start on the battlefield of the ability of `def` that a creature wearing it has.
pub(super) fn worn(def: &'static CardDef, label: impl Into<String>) -> Opening {
    let place = if is_aura(def) { Place::Hand } else { IN_PLAY };
    bare(def, place, label)
}

/// A creature with `filter`'s printed characteristics, for the seat that attacks with it, whose
/// name nothing in `opening` has.
pub(super) fn attacker(
    def: &CardDef,
    opening: &Opening,
    filter: Filter,
    seat: vellum_card::Seat,
) -> Option<vellum_scenario::Permanent> {
    partners::attacker(def, seat, filter, &|name| present(opening, name))
}
