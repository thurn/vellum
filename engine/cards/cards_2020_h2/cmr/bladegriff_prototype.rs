// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladegriff Prototype {5}
//! Artifact Creature — Griffin, 3/2
//!
//! Flying
//! Whenever this creature deals combat damage to a player, destroy target nonland permanent of that
//! player's choice that one of your opponents controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladegriffPrototype
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::permanent(Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]))
                .chosen_by_carried_player(),
            )
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
