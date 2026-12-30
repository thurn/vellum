// Generated from the card store by `just card header`: notes go below the end marker.
//! Warrior's Oath {R}{R}
//! Sorcery
//!
//! Take an extra turn after this one. At the beginning of that turn's end step, you lose the game.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarriorsOath
    .abilities(&[
        Ability::spell().effect(&extra_turn_with_trigger(you(), 1)),
        Ability::triggered(&Trigger::during_extra_turn(TurnStep::End)).effect(&lose_game(you())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
