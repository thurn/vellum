//! Openings for a card that no other opening could play, because of where its own ability starts:
//! an Attraction that is visited, a spell for a creature its caster blocks with, and a spell that
//! asks about every permanent in turn.

use vellum_card::{
    Ability, AbilityKind, CardDef, Effect, Filter, ManaCost, Node, TargetKind, TargetSpec,
    TriggerEvent, Types,
};
use vellum_engine::TurnStep;
use vellum_engine::card::FaceIx;
use vellum_scenario::{P0, P1, Permanent};

use super::{Opening, lands_for_mana_spent};
use crate::derive::instructions;
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, partners};
use crate::names;

/// The openings of `def` for each of these that it is.
pub(in crate::derive) fn openings(def: &'static CardDef) -> Vec<Opening> {
    [visited(def), own_blocker(def), few_permanents(def)]
        .into_iter()
        .flatten()
        .collect()
}

/// The visit of an Attraction by the roll of a 6, which every Attraction has lit up.
fn visited(def: &'static CardDef) -> Option<Opening> {
    let visits = def.front().abilities.iter().any(|ability| {
        (ability.trigger()).is_some_and(|trigger| trigger.event == TriggerEvent::Visited)
    });
    if !visits {
        return None;
    }
    let place = Place::Battlefield(FaceIx::FRONT);
    let mut out = Opening::new(def, place, "visited");
    out.start = out.start.visits(P0, 6);
    // For a visit that does something to a creature you control.
    out.permanent(P0, names::GRIZZLY_BEARS);
    for target in def.front().abilities.iter().flat_map(Ability::targets) {
        if target.kind == TargetKind::GraveyardCard {
            out.graveyard_target(def, target.filter);
        }
    }
    Some(out)
}

/// The cast of a spell for a blocking creature you control, on the opponent's turn: a creature
/// that the target's filter accepts blocks for player 0.
fn own_blocker(def: &'static CardDef) -> Option<Opening> {
    let blocks = |target: &&TargetSpec| {
        let mut found = false;
        target.filter.walk(&mut |node| {
            found |= matches!(node, Node::Filter(Filter::Blocking));
        });
        found && target.kind == TargetKind::Permanent
    };
    let target = def.front().spell_ability()?.targets().iter().find(blocks)?;
    let blocker = partners::blocker(def, P0, target.filter)?;
    let mut out = Opening::new(def, Place::Hand, "cast on your blocker");
    out.start = out.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
    out.permanent(P0, blocker.card);
    out.admit(def, blocker.card);
    // The opponent's other creatures are a flier and a tapped one, which it can't block.
    out.permanent(P1, names::GRIZZLY_BEARS);
    out.stimuli.extend([
        Stimulus::PassUntil(LAST_TURN, TurnStep::DeclareBlockers),
        Stimulus::PassPriorityTo(P0),
    ]);
    out.cast(def, P0, def.name);
    Some(out)
}

/// The cast of an instant or sorcery that does something for each of many permanents, with only
/// the lands that pay for it and one creature of the opponent's. The lands of the usual position
/// are so many that a run which answers a question about each one never ends. The opponent has no
/// land, because Vellum asks for the order of lands with different names and the oracles do not.
fn few_permanents(def: &'static CardDef) -> Option<Opening> {
    let front = def.front();
    let spell = front.types.intersects(Types::INSTANT.union(Types::SORCERY));
    let each = (front.abilities.iter())
        .filter(|ability| ability.kind() == AbilityKind::Spell)
        .flat_map(instructions)
        .any(|(effect, _)| effect.any(&|e| matches!(e, Effect::ForEachObject { .. })));
    if !spell || !each {
        return None;
    }
    let lands = lands_for_mana_spent(front.cost, ManaCost::NONE)?;
    let mut out = Opening::new(def, Place::Hand, "cast among few permanents");
    let players = &mut out.start.setup.players;
    players[P0.index()].permanents = Vec::leak(lands);
    players[P1.index()].permanents = const { &[Permanent::new(names::GRIZZLY_BEARS)] };
    out.cast(def, P0, def.name);
    Some(out)
}
