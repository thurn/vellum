// Generated from the card store by `just card header`: notes go below the end marker.
//! Micromancer {3}{U}
//! Creature — Human Wizard, 3/3
//!
//! When this creature enters, you may search your library for an instant or sorcery card with mana
//! value 1, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Phase draft d4cd01f860ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Micromancer
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[
                mana_value_is(1),
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            ]),
            Found::RevealToHand,
        ),
    ))])
    .card();
