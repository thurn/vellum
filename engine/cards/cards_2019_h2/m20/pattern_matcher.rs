// Generated from the card store by `just card header`: notes go below the end marker.
//! Pattern Matcher {4}
//! Artifact Creature — Golem, 3/3
//!
//! When this creature enters, you may search your library for a card with the same name as another
//! creature you control, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatternMatcher
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::SameNameAs(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))),
            Found::RevealToHand,
        ),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
