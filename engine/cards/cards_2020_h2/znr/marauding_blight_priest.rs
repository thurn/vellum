// Generated from the card store by `just card header`: notes go below the end marker.
//! Marauding Blight-Priest {2}{B}
//! Creature — Vampire Cleric, 3/2
//!
//! Whenever you gain life, each opponent loses 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaraudingBlightPriest
    .abilities(
        &[Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&lose_life(each_opponent(), 1))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
