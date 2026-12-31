//! Openings for a fixed amount of damage to a target that the usual positions have no large
//! enough example of: one mode of several, an ability paid for with a sacrifice, and one that
//! targets an attacking creature of a type.
//!
//! A creature that dies to the printed damage dies to one more as well. One that survives keeps
//! the damage marked on it, which the scenario's end compares.

use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, CostPart, Effect, Filter, Node, Objects, Recipients,
    TargetKind, TargetSpec,
};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, Pick};
use vellum_scenario_types::ME;

use super::reach::{attacker, opening_for, prepare, present, reach};
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::derive::recipe::Opening;
use crate::derive::witness::damage::{
    add_permanent, dealt_by_this, pick_surviving_recipient, toughened,
};

/// The amount and the target's filter of the damage `effect` deals to one targeted permanent.
fn dealt(effect: &Effect, targets: &[TargetSpec]) -> Option<(u8, Filter)> {
    let found = std::cell::Cell::new(None);
    effect.any(&|e| {
        for dealt in dealt_by_this(e) {
            if let (Recipients::Permanents(Objects::Target(target)), Amount::Fixed(amount @ 1..)) =
                dealt
            {
                found.set(
                    targets
                        .get(target.index())
                        .filter(|spec| spec.kind == TargetKind::Permanent)
                        .map(|spec| (amount, spec.filter)),
                );
            }
        }
        found.get().is_some()
    });
    found.get()
}

pub(super) fn openings(def: &'static CardDef, i: usize, ability: &Ability, out: &mut Vec<Opening>) {
    if let Some(modal) = ability.modes() {
        if modal.choose.max < 2 || ability.kind() != AbilityKind::Spell {
            return;
        }
        for (mode, chosen) in modal.modes.iter().enumerate() {
            if let Some((amount, filter)) = dealt(chosen.effect, chosen.targets) {
                out.extend(one_mode(def, i, ability, mode, amount, filter));
            }
        }
        return;
    }
    for (effect, targets) in crate::derive::instructions(ability) {
        let Some((amount, filter)) = dealt(effect, targets) else {
            continue;
        };
        let mut attacking = false;
        filter.walk(&mut |node| attacking |= matches!(node, Node::Filter(Filter::Attacking)));
        if attacking {
            out.extend(to_an_attacker(def, i, ability, amount, filter));
        } else if (ability.cost().parts().iter()).any(|part| matches!(part, CostPart::Chosen(..))) {
            out.extend(paid_for(def, i, ability, amount, filter));
        }
    }
}

/// Choose only the mode that deals damage, with one creature its target accepts.
fn one_mode(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    mode: usize,
    amount: u8,
    filter: Filter,
) -> Option<Opening> {
    let mut opening = opening_for(
        def,
        ability,
        format!("deal {amount} with mode {mode} to a creature that survives"),
    );
    let (seat, creature) =
        pick_surviving_recipient(def, filter, amount, &|name| present(&opening, name))?;
    add_permanent(&mut opening, def, seat, creature);
    if !reach(def, i, ability, &mut opening) {
        return None;
    }
    opening.stimuli.extend([
        Stimulus::Aim(ME.answers(DecisionKind::Mode, Pick::Number { n: mode as u64 })),
        Stimulus::Aim(ME.answers(DecisionKind::Mode, Pick::Pass)),
    ]);
    opening.aim(P0, creature.card);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Pay a cost that takes a permanent, and damage a creature of the opponent's that survives.
fn paid_for(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    amount: u8,
    filter: Filter,
) -> Option<Opening> {
    let mut opening = opening_for(
        def,
        ability,
        format!("pay to deal {amount} to a creature that survives"),
    );
    let (seat, creature) = pick_surviving_recipient(def, filter, amount, &|_| false)?;
    add_permanent(&mut opening, def, seat, creature);
    if !prepare(def, ability, &mut opening) || !reach(def, i, ability, &mut opening) {
        return None;
    }
    opening.aim(P0, creature.card);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Damage an attacking creature of player 0's that survives.
fn to_an_attacker(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    amount: u8,
    filter: Filter,
) -> Option<Opening> {
    let mut opening = opening_for(
        def,
        ability,
        format!("deal {amount} to an attacker that survives"),
    );
    if matches!(opening.place, Place::Hand) && ability.kind() != AbilityKind::Spell {
        return None;
    }
    let creature = toughened(attacker(def, &opening, filter, P0)?, amount);
    add_permanent(&mut opening, def, P0, creature);
    opening
        .stimuli
        .push(Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers));
    if !reach(def, i, ability, &mut opening) {
        return None;
    }
    opening.aim(P0, creature.card);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}
