// Generated from the card store by `just card header`: notes go below the end marker.
//! Trophy Mage {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, you may search your library for an artifact card with mana value 3,
//! reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Phase draft 9366130c6a33: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrophyMage
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_is(3)]),
            Found::RevealToHand,
        ),
    ))])
    .card();
