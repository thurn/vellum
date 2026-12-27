// Generated from the card store by `just card header`: notes go below the end marker.
//! Debt to the Deathless {X}{W}{W}{B}{B}
//! Sorcery
//!
//! Each opponent loses two times X life. You gain life equal to the life lost this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DebtToTheDeathless
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::LoseLife {
            player: each_opponent(),
            amount: Amount::Times(2, &Amount::X),
        },
        Effect::GainLife {
            player: you(),
            amount: Amount::ThatMany,
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
