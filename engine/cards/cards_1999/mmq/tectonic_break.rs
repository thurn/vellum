// Generated from the card store by `just card header`: notes go below the end marker.
//! Tectonic Break {X}{R}{R}
//! Sorcery
//!
//! Each player sacrifices X lands of their choice.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TectonicBreak
    .abilities(&[Ability::spell().effect(&Effect::SacrificeChosen {
        player: each_player(),
        filter: Filter::Types(Types::LAND),
        count: Amount::X,
        distinct_types: Types::NONE,
        other: false,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
