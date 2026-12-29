// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Copper Dragon {4}{R}{R}
//! Creature — Elder Dragon, 6/5
//!
//! Flying
//! Whenever this creature deals combat damage to a player, roll a d20. You create a number of
//! Treasure tokens equal to the result.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::TREASURE;

static ROLL_AND_TREASURE: Effect = sequence(&[
    Effect::roll_d(20, &[]),
    Effect::CreateTokens {
        player: Players::You,
        token: &TREASURE,
        count: Amount::ThatMany,
        arrival: Arrival::NONE,
    },
]);

pub static CARD: CardDef = Printed::AncientCopperDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&ROLL_AND_TREASURE),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
