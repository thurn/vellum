//! Openings that regenerate a permanent and then destroy it with an ability the earlier shield
//! positions can't use: an activated ability whose cost takes other permanents, one for a kind
//! of attacker, a spell cast only as its caster is attacked, and a trigger that waits for a
//! spell, for another permanent, or for what an Aura or Equipment is attached to.
//!
//! "Regenerate target permanent" leaves nothing to see until the permanent would be destroyed
//! ([CR 701.19a]): "The next time [permanent] would be destroyed this turn, instead remove all
//! damage marked on it and its controller taps it." So the permanent stays, unless the effect
//! says it can't be regenerated.
//!
//! [CR 701.19a]: https://yawgatog.com/resources/magic-rules/#R70119a

use std::cell::Cell;

use vellum_card::{
    Ability, AbilityKind, CardDef, CostPart, Effect, Filter, Node, Objects, Seat, Subject,
    TriggerEvent,
};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, P1, Permanent};

use super::reach::{WEARER, attacker, is_aura, opening_for, prepare, present, reach, wear, worn};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, TURN, partners};
use crate::derive::recipe::Opening;
use crate::derive::witness::damage::add_permanent;
use crate::{names, props};

/// The filter of the target that `ability` destroys.
fn destroyed(ability: &Ability) -> Option<Filter> {
    crate::derive::instructions(ability).find_map(|(effect, targets)| {
        let found = Cell::new(None);
        effect.any(&|e| {
            if let Effect::Destroy {
                objects: Objects::Target(target),
                ..
            } = e
            {
                found.set(targets.get(target.index()).map(|spec| spec.filter));
            }
            found.get().is_some()
        });
        found.get()
    })
}

fn names_attacking(filter: Filter) -> bool {
    let mut attacking = false;
    filter.walk(&mut |node| attacking |= matches!(node, Node::Filter(Filter::Attacking)));
    attacking
}

/// Cast Reknit on `card`.
fn shield(def: &CardDef, opening: &mut Opening, card: &'static str) {
    opening.permanent(P0, names::FOREST);
    opening.permanent(P0, names::FOREST);
    opening.cast(def, P0, names::REKNIT);
    opening.aim(P0, card);
}

/// A permanent `filter` accepts with a name nothing else in `opening` has.
fn target_for(def: &CardDef, opening: &Opening, filter: Filter) -> Option<(Seat, Permanent)> {
    partners::candidate(def, filter, &|name| {
        present(opening, name) || name == WEARER
    })
    .filter(|(_, permanent)| !permanent.token)
}

pub(super) fn openings(def: &'static CardDef, i: usize, ability: &Ability, out: &mut Vec<Opening>) {
    if def.name == names::REKNIT {
        return;
    }
    let Some(filter) = destroyed(ability) else {
        return;
    };
    if names_attacking(filter) {
        out.extend(destroy_an_attacker(def, i, ability, filter));
    } else if is_aura(def) {
        out.extend(destroy_with_an_aura(def, i, ability, filter));
    } else {
        out.extend(destroy_a_permanent(def, i, ability, filter));
    }
}

/// Shield a permanent, then use an activated ability whose cost chooses others, or bring about
/// a trigger on another permanent entering or a spell being cast.
fn destroy_a_permanent(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    filter: Filter,
) -> Option<Opening> {
    let chooses = (ability.cost().parts().iter()).any(|part| matches!(part, CostPart::Chosen(..)));
    let watches = ability.trigger().is_some_and(|t| {
        matches!(t.event, TriggerEvent::Enters | TriggerEvent::Casts)
            && matches!(t.subject, Subject::A(_) | Subject::Another(_))
    });
    if !(ability.kind() == AbilityKind::Activated && chooses || watches) {
        return None;
    }
    let mut opening = opening_for(def, ability, "destroy a shielded permanent");
    if !prepare(def, ability, &mut opening) {
        return None;
    }
    let (seat, target) = target_for(def, &opening, filter)?;
    add_permanent(&mut opening, def, seat, target);
    shield(def, &mut opening, target.card);
    if !reach(def, i, ability, &mut opening) {
        return None;
    }
    opening.aim(P0, target.card);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Enchant a creature, shield another permanent, and bring about the Aura's trigger.
fn destroy_with_an_aura(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    filter: Filter,
) -> Option<Opening> {
    ability.trigger()?;
    let mut opening = worn(def, "destroy a shielded permanent with the Aura's trigger");
    let (seat, target) = target_for(def, &opening, filter)?;
    wear(def, &mut opening).then_some(())?;
    add_permanent(&mut opening, def, seat, target);
    shield(def, &mut opening, target.card);
    if !reach(def, i, ability, &mut opening) {
        return None;
    }
    opening.aim(P0, target.card);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Equip a creature, shield another permanent, and activate the ability the Equipment gives.
pub(super) fn destroy_with_the_wearer(def: &'static CardDef) -> Option<Opening> {
    if def.name == names::REKNIT || is_aura(def) || super::equip_ability(def.front()).is_none() {
        return None;
    }
    let (index, filter) = def
        .front()
        .grants
        .iter()
        .enumerate()
        .find_map(|(i, granted)| {
            (granted.kind() == AbilityKind::Activated)
                .then(|| destroyed(granted))
                .flatten()
                .map(|filter| (i, filter))
        })?;
    let index = u8::try_from(index).ok()?;
    let mut opening = worn(
        def,
        "destroy a shielded permanent with the equipped creature",
    );
    let (seat, target) = target_for(def, &opening, filter)?;
    wear(def, &mut opening).then_some(())?;
    add_permanent(&mut opening, def, seat, target);
    shield(def, &mut opening, target.card);
    opening
        .stimuli
        .push(Stimulus::Try(Action::activate_granted(P0, WEARER, index)));
    opening.aim(P0, target.card);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Shield an attacking creature and destroy it: the opponent's, for a spell that is cast only
/// as its caster is attacked, or player 0's, where the filter takes none of the plain
/// creatures the earlier combat positions attack with.
fn destroy_an_attacker(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    filter: Filter,
) -> Option<Opening> {
    let attacked = ability.kind() == AbilityKind::Spell && def.front().cast_condition.is_some();
    let seat = if attacked { P1 } else { P0 };
    let mut opening = opening_for(def, ability, "destroy a shielded attacker");
    let creature = attacker(def, &opening, filter, seat)?;
    if !attacked && creature.card == props::VANILLA.card {
        return None;
    }
    add_permanent(&mut opening, def, seat, creature);
    // The shield lasts all turn, so it comes before the attack. XMage plays only the first of
    // two spells that the defending player casts in one declare attackers step.
    let turn = if attacked {
        opening.stimuli.extend([
            Stimulus::PassUntil(LAST_TURN, TurnStep::Upkeep),
            Stimulus::PassPriorityTo(P0),
        ]);
        LAST_TURN
    } else {
        TURN
    };
    shield(def, &mut opening, creature.card);
    opening.stimuli.extend([
        Stimulus::PassUntil(turn, TurnStep::DeclareAttackers),
        Stimulus::PassPriorityTo(P0),
    ]);
    if !reach(def, i, ability, &mut opening) {
        return None;
    }
    opening.aim(P0, creature.card);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}
