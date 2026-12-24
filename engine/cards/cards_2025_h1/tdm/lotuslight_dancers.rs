// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotuslight Dancers {2}{B}{G}{U}
//! Creature — Zombie Bard, 3/6
//!
//! Lifelink
//! When this creature enters, search your library for a black card, a green card, and a blue card.
//! Put those cards into your graveyard, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LotuslightDancers
    .keywords(Keywords::LIFELINK)
    .abilities(&[when_enters(&Effect::Search {
        player: you(),
        filter: Filter::AnyOf(&[
            Filter::Colors(Colors::BLACK),
            Filter::Colors(Colors::GREEN),
            Filter::Colors(Colors::BLUE),
        ]),
        count: Amount::Fixed(3),
        found: Found::OneOfEach(PutTo::Graveyard),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
