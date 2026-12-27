// Generated from the card store by `just card header`: notes go below the end marker.
//! Conflux {3}{W}{U}{B}{R}{G}
//! Sorcery
//!
//! Search your library for a white card, a blue card, a black card, a red card, and a green card.
//! Reveal those cards, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Conflux
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: Filter::AnyOf(&[
            Filter::Colors(Colors::WHITE),
            Filter::Colors(Colors::BLUE),
            Filter::Colors(Colors::BLACK),
            Filter::Colors(Colors::RED),
            Filter::Colors(Colors::GREEN),
        ]),
        count: Amount::Fixed(5),
        found: Found::OneOfEach(PutTo::Hand { reveal: true }),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
