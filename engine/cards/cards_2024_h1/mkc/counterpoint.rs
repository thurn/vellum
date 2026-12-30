// Generated from the card store by `just card header`: notes go below the end marker.
//! Counterpoint {3}{U}{B}
//! Instant
//!
//! Counter target spell. You may cast a creature, instant, sorcery, or planeswalker spell from your
//! graveyard with mana value less than or equal to that spell's mana value without paying its mana
//! cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Read of the face that would be cast, not of the card (see CR 601.3e).
static TERMS: CastTerms = CastTerms::FREE.spells(&Filter::AnyOf(&[
    Filter::Types(Types::CREATURE),
    Filter::Types(Types::INSTANT),
    Filter::Types(Types::SORCERY),
    Filter::Types(Types::PLANESWALKER),
]));

pub static CARD: CardDef = Printed::Counterpoint
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            Effect::MayCast {
                player: you(),
                card: cards_in(Zone::Graveyard, &Players::You, Filter::Any),
                terms: &TERMS,
                free_below: Some(Amount::Plus(1, &Amount::ManaValue(target()))),
                copy: false,
                face: CastFace::Up,
                within_x: false,
                any_number: false,
                instead: None,
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
