// Generated from the card store by `just card header`: notes go below the end marker.
//! Erdwal Illuminator {1}{U}
//! Creature — Spirit, 1/3
//!
//! Flying
//! Whenever you investigate for the first time each turn, investigate an additional time.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::ErdwalIlluminator
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::investigates(Players::You))
        .first_time_each_turn()
        .effect(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
