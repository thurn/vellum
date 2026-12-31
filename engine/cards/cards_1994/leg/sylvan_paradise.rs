// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Paradise {G}
//! Instant
//!
//! One or more target creatures become green until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvanParadise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, u8::MAX))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::GREEN)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
