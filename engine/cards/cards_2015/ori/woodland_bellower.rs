// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodland Bellower {4}{G}{G}
//! Creature — Beast, 6/5
//!
//! When this creature enters, you may search your library for a nonlegendary green creature card
//! with mana value 3 or less, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Phase draft bb7bc53a8ae6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodlandBellower
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                mana_value_at_most(3),
                Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                Filter::Colors(Colors::GREEN),
            ]),
            Found::OntoBattlefield,
        ),
    ))])
    .card();
