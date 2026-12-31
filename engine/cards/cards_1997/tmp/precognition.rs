// Generated from the card store by `just card header`: notes go below the end marker.
//! Precognition {4}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, you may look at the top card of target opponent's library. If
//! you do, you may put that card on the bottom of that player's library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Precognition
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&may(you(), &fateseal(you(), target_player()))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
