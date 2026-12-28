// Generated from the card store by `just card header`: notes go below the end marker.
//! Invigorating Falls {2}{G}{G}
//! Sorcery
//!
//! You gain life equal to the number of creature cards in all graveyards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvigoratingFalls
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::EachPlayer,
            Filter::Types(Types::CREATURE),
        )),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
