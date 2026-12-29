// Generated from the card store by `just card header`: notes go below the end marker.
//! Shinestriker {4}{U}{U}
//! Creature — Elemental, 3/3
//!
//! Flying
//! Vivid — When this creature enters, draw cards equal to the number of colors among permanents you
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shinestriker
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::Draw {
        player: you(),
        count: Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
    })])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
