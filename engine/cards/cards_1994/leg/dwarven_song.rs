// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Song {R}
//! Instant
//!
//! One or more target creatures become red until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenSong
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, u8::MAX))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::RED)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
