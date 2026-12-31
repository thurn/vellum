// Generated from the card store by `just card header`: notes go below the end marker.
//! The Abyss {3}{B}
//! World Enchantment
//!
//! At the beginning of each player's upkeep, destroy target nonartifact creature that player
//! controls of their choice. It can't be regenerated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheAbyss
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .target(
                &TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Not(&Filter::Types(Types::ARTIFACT)),
                ]))
                .chosen_by_that_player(),
            )
            .effect(&destroy_without_regeneration(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
