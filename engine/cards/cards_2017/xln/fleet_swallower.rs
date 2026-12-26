// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleet Swallower {5}{U}{U}
//! Creature — Fish, 6/6
//!
//! Whenever this creature attacks, target player mills half their library, rounded up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetSwallower
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::player())
        .effect(&Effect::Mill {
            player: target_player(),
            count: Amount::Half {
                of: &Amount::Count(&library_of(&target_player())),
                round_up: true,
            },
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
