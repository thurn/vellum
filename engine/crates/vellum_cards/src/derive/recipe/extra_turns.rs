//! The openings of a replacement about extra turns: each player is given one, and a permanent that
//! gives one as it is destroyed.

use vellum_card::{Ability, CardDef, Replaced, Rewrite, Types};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1};
use vellum_scenario_types::{ME, THEM};

use super::Opening;
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN};
use crate::names;

/// Adds the openings to `out`. Each goes on to the main phase after the turn in question, whose
/// active player has drawn a card.
pub(super) fn openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let Place::Battlefield(face) = place else {
            continue;
        };
        let face = def.face(face);
        let replacements = || face.abilities.iter().filter_map(Ability::replacement);
        if replacements().any(|r| matches!(r.replaces, Replaced::BeginExtraTurn(_))) {
            for (player, turn) in [(P0, TURN), (P1, LAST_TURN)] {
                let mut opening = Opening::new(def, place, "give a player an extra turn");
                opening.own_turn(player);
                for _ in 0..5 {
                    opening.permanent(player, names::ISLAND);
                }
                opening.cast(def, player, names::TIME_WARP);
                let caster = if player == P0 { ME } else { THEM };
                opening
                    .stimuli
                    .push(Stimulus::Aim(caster.targets_player(caster)));
                opening
                    .stimuli
                    .push(Stimulus::PassUntil(turn + 1, TurnStep::PrecombatMain));
                out.push(opening);
            }
        }
        if replacements().any(|r| r.rewrite == Rewrite::ExileAndTakeTurn)
            && face.types.contains(Types::ARTIFACT)
        {
            let mut opening = Opening::new(def, place, "destroy the source for an extra turn");
            for _ in 0..2 {
                opening.permanent(P0, names::MOUNTAIN);
            }
            opening.cast(def, P0, names::SHATTER);
            opening.aim(P0, def.name);
            opening
                .stimuli
                .push(Stimulus::PassUntil(TURN + 1, TurnStep::PrecombatMain));
            out.push(opening);
        }
    }
}
