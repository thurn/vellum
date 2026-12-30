// Generated from the card store by `just card header`: notes go below the end marker.
//! Taste of Paradise {3}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, you may pay {1}{G} any number of times.
//! You gain 3 life plus an additional 3 life for each additional {1}{G} you paid.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TasteOfParadise
    .casting(&[CastingOption::Repeated(mana("{1}{G}"))])
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Plus(
            3,
            &Amount::Times(3, &Amount::Paid(PaidAmount::TimesPaid(0))),
        ),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
