// Generated from the card store by `just card header`: notes go below the end marker.
//! Thieving Otter {2}{U}
//! Creature — Otter, 2/2
//!
//! Whenever this creature deals damage to an opponent, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThievingOtter
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&draw(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
