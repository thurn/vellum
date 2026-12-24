// Generated from the card store by `just card header`: notes go below the end marker.
//! Githzerai Monk {4}{W}
//! Creature — Gith Monk, 3/2
//!
//! Flash
//! Flying
//! Psychic Defense — When this creature enters, tap all creatures you don't control.
// End of the generated card header.
// Provisional (unread 0f48e2692758, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GithzeraiMonk
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[when_enters(&Effect::Tap(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Whose(&Players::You)),
    ]))))])
    .flavor_words(&[FlavorWord::new(0, "Psychic Defense")])
    .card();
