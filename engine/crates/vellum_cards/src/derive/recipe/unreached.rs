//! Openings and positions for a card that nothing else could play: a card in a graveyard for its
//! target or its count, lands for its hybrid mana, a spell for it to answer or to be spliced
//! onto, and two blocking creatures. Only a card with no scenario yet gets these, so no other
//! card's scenario numbers move.

use vellum_card::{AbilityKind, CardDef, Filter, Node, Objects, TargetKind};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};

use super::opening::Opening;
use super::{CombatAction, Recipe, open_recipe, stack};
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, start};
use crate::{names, props};

pub(in crate::derive) fn openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = stack::aimed::openings(def);
    out.extend(spliced(def));
    out.extend(two_blockers(def));
    out
}

/// The starting position with a card in a graveyard for each filter of cards there that `def`
/// targets or counts, and a land for each hybrid symbol of its cost. `None` when it needs
/// neither.
pub(in crate::derive) fn position(def: &'static CardDef, place: Place) -> Option<Scenario> {
    if !matches!(place, Place::Hand | Place::Graveyard) {
        return None;
    }
    let mut opening = Opening::new(def, place, "");
    opening.start = start(def, place, None);
    let mut filters: Vec<Filter> = (def.front().abilities.iter())
        .flat_map(vellum_card::Ability::targets)
        .filter(|spec| spec.kind == TargetKind::GraveyardCard)
        .map(|spec| spec.filter)
        .collect();
    def.walk(&mut |node| {
        if let Node::Objects(Objects::InZoneOf {
            zone: Zone::Graveyard,
            filter,
            ..
        }) = node
        {
            filters.push(*filter);
        }
    });
    let mut changed = false;
    for filter in filters {
        changed |= opening.graveyard_target(def, filter);
    }
    for (colors, count) in def.front().cost.hybrid.pairs() {
        let land = [
            names::PLAINS,
            names::ISLAND,
            names::SWAMP,
            names::MOUNTAIN,
            names::FOREST,
        ][colors.trailing_zeros() as usize];
        for _ in 0..count {
            opening.permanent(P0, land);
            changed = true;
        }
    }
    changed.then_some(opening.start)
}

/// Player 0 casts an Arcane spell that draws a card, and may splice the card onto it (see CR
/// 702.47a), the only way to use one with no mana cost.
fn spliced(def: &'static CardDef) -> Option<Opening> {
    let arcane = names::REACH_THROUGH_MISTS;
    let splices = (def.front().abilities.iter()).any(|a| a.splice().is_some());
    if !splices || def.name == arcane {
        return None;
    }
    let mut opening = Opening::new(def, Place::Hand, "splice onto an Arcane spell");
    opening.cast(def, P0, arcane);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// For a spell with two targets that must be blocking: two creatures block one attacker. With
/// one possible blocker the spell can't be cast.
fn two_blockers(def: &'static CardDef) -> Vec<Opening> {
    let blocking = |ability: &vellum_card::Ability| {
        let count = ability.targets().iter().filter(|spec| {
            let mut found = false;
            spec.filter.walk(&mut |node| {
                found |= matches!(node, Node::Filter(Filter::Blocking));
            });
            found
        });
        ability.kind() == AbilityKind::Spell && count.count() == 2
    };
    if !def.front().abilities.iter().any(blocking) {
        return Vec::new();
    }
    let recipe = Recipe::TargetAttacker {
        attacker: P0,
        action: CombatAction::Cast,
        step: TurnStep::DeclareBlockers,
        through_damage: false,
    };
    let Some(mut both) = open_recipe(def, Place::Hand, recipe) else {
        return Vec::new();
    };
    "cast on two blockers".clone_into(&mut both.label);
    both.permanent(P1, props::GREEN_CREATURE.card);
    both.permanent(P1, props::GREEN_WHITE_CREATURE.card);
    let Some(mut alone) = open_recipe(def, Place::Hand, recipe) else {
        return Vec::new();
    };
    "no cast on a lone blocker".clone_into(&mut alone.label);
    alone.stimuli.pop();
    alone.stimuli.extend([
        Stimulus::Try(Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: def.name,
            available: false,
        })),
        Stimulus::Keep,
    ]);
    vec![both, alone]
}
