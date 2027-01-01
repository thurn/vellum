// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx of the Second Sun {6}{U}{U}
//! Creature — Sphinx, 6/6
//!
//! Flying
//! At the beginning of each of your postcombat main phases, there is an additional beginning phase
//! after this phase. (The beginning phase includes the untap, upkeep, and draw steps.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxOfTheSecondSun
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PostcombatMain, Players::You)).effect(
            &Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Main,
                phases: &[TurnPhase::Beginning],
                only: None,
            }),
        ),
    ])
    .card();
