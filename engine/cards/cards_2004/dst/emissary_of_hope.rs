// Generated from the card store by `just card header`: notes go below the end marker.
//! Emissary of Hope {1}{W}{W}
//! Creature — Spirit, 2/1
//!
//! Flying
//! Whenever this creature deals combat damage to a player, you gain 1 life for each artifact that
//! player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmissaryOfHope
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents_controlled_by(
                &Players::ThatPlayer,
                Filter::Types(Types::ARTIFACT),
            )),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
