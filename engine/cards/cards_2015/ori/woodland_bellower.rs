// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodland Bellower {4}{G}{G}
//! Creature — Beast, 6/5
//!
//! When this creature enters, you may search your library for a nonlegendary green creature card
//! with mana value 3 or less, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread bb7bc53a8ae6, rulings, ui): `just set debt` says what is left to settle.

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
