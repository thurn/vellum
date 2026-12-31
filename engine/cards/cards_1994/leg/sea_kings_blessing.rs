// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Kings' Blessing {U}
//! Instant
//!
//! One or more target creatures become blue until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaKingsBlessing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, u8::MAX))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::BLUE)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
