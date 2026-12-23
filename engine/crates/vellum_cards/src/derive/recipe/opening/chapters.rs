//! The opening position for a Saga's chapter ability.

use vellum_card::{CardDef, CounterKind, TargetKind};
use vellum_engine::TurnStep;
use vellum_scenario::P0;

use super::Opening;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};

/// Cross a single chapter threshold using the turn-based action at precombat main.
pub(super) fn chapter_opening(def: &'static CardDef, place: Place, chapter: u8) -> Option<Opening> {
    let Place::Battlefield(face) = place else {
        return None;
    };
    let mut out = Opening::new(def, place, format!("reach chapter {chapter}"));
    out.start = out.start.at(TURN, P0, TurnStep::Draw);
    let setup = &mut out.start.setup.players[P0.index()];
    let mut permanents = setup.permanents.to_vec();
    let saga = permanents.iter_mut().find(|p| p.card == def.name)?;
    *saga = saga.counters(CounterKind::Lore, chapter - 1);
    setup.permanents = Vec::leak(permanents);
    out.stimuli = vec![Stimulus::PassUntil(TURN, TurnStep::PrecombatMain)];
    for ability in def.face(face).abilities {
        if ability
            .chapter_numbers()
            .is_some_and(|(first, last)| (first..=last).contains(&chapter))
        {
            for target in ability.targets() {
                if target.kind == TargetKind::GraveyardCard {
                    out.graveyard_target(def, target.filter);
                }
            }
        }
    }
    Some(out)
}
