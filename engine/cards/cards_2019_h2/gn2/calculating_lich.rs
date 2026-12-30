// Generated from the card store by `just card header`: notes go below the end marker.
//! Calculating Lich {4}{B}{B}
//! Creature — Zombie Wizard, 5/5
//!
//! Menace
//! Whenever a creature attacks one of your opponents, that player loses 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalculatingLich
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Attacks,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        }
        .attacking(Players::EachOpponent),
    )
    .effect(&lose_life(that_player(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
