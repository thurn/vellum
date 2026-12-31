//! Openings for a card that no other opening could play, because of where its own ability starts:
//! an Attraction that is visited, and a spell for a creature its caster blocks with.

use vellum_card::{Ability, CardDef, Filter, Node, TargetKind, TargetSpec, TriggerEvent};
use vellum_engine::TurnStep;
use vellum_engine::card::FaceIx;
use vellum_scenario::{P0, P1};

use super::Opening;
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, partners};
use crate::names;

/// The openings of `def` for each of these that it is.
pub(in crate::derive) fn openings(def: &'static CardDef) -> Vec<Opening> {
    [visited(def), own_blocker(def)]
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
