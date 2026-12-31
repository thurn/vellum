// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaded Response {1}{U}
//! Instant
//!
//! Counter target spell if it shares a color with a creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Filter = Filter::All(&[creature(), yours()]);

pub static CARD: CardDef = Printed::JadedResponse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_then(
            Condition::Is(target(), Filter::SharesColorWith(&YOUR_CREATURES)),
            &counter(target()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
