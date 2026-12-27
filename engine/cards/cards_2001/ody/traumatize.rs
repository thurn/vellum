// Generated from the card store by `just card header`: notes go below the end marker.
//! Traumatize {3}{U}{U}
//! Sorcery
//!
//! Target player mills half their library, rounded down.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Traumatize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Mill {
            player: target_player(),
            count: Amount::Half {
                of: &Amount::Count(&library_of(&target_player())),
                round_up: false,
            },
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
