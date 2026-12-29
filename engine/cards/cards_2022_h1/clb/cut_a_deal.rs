// Generated from the card store by `just card header`: notes go below the end marker.
//! Cut a Deal {2}{W}
//! Sorcery
//!
//! Each opponent draws a card, then you draw a card for each opponent who drew a card this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CutADeal
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(each_opponent(), 1),
        Effect::Draw {
            player: Players::You,
            count: Amount::ThatMany,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
