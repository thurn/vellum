// Generated from the card store by `just card header`: notes go below the end marker.
//! Topple {2}{W}
//! Sorcery
//!
//! Exile target creature with the greatest power among creatures on the battlefield. (If two or
//! more creatures are tied for greatest power, target any one of them.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Topple
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Greatest(Stat::Power, Types::CREATURE),
        ])))
        .effect(&exile(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
