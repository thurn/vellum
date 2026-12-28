// Generated from the card store by `just card header`: notes go below the end marker.
//! Emissary of Despair {1}{B}{B}
//! Creature — Spirit, 2/1
//!
//! Flying
//! Whenever this creature deals combat damage to a player, that player loses 1 life for each
//! artifact they control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmissaryOfDespair
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::LoseLife {
            player: that_player(),
            amount: Amount::Times(
                1,
                &Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::Types(Types::ARTIFACT),
                )),
            ),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
