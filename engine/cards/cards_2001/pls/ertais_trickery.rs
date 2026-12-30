// Generated from the card store by `just card header`: notes go below the end marker.
//! Ertai's Trickery {U}
//! Instant
//!
//! Counter target spell if it was kicked.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErtaisTrickery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_then(
            Condition::Is(target(), Filter::WasKicked),
            &counter(target()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
