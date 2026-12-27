// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaddi Lifestrider {4}{G}
//! Creature — Elemental, 2/8
//!
//! When this creature enters, you may tap any number of untapped creatures you control. You gain 2
//! life for each creature tapped this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaddiLifestrider
    .abilities(&[when_enters(&sequence(&[
        sequence(&[
            choose_any_number(
                you(),
                cards_in(
                    Zone::Battlefield,
                    &you(),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Tapped)]),
                ),
                Prompt::new(Purpose::Choose),
            ),
            Effect::Tap(those()),
        ]),
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(2, &Amount::ThatMany),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
