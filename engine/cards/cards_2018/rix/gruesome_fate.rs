// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruesome Fate {2}{B}
//! Sorcery
//!
//! Each opponent loses 1 life for each creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruesomeFate
    .abilities(&[Ability::spell().effect(&Effect::LoseLife {
        player: each_opponent(),
        amount: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
