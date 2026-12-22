// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasure Mage {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, you may search your library for an artifact card with mana value 6 or
//! greater, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Phase draft 543008422345: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreasureMage
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_least(6)]),
            Found::RevealToHand,
        ),
    ))])
    .card();
