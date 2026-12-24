// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasure Mage {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, you may search your library for an artifact card with mana value 6 or
//! greater, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 543008422345, rulings, ui): `just set debt` says what is left to settle.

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
