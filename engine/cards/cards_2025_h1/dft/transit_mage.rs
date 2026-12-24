// Generated from the card store by `just card header`: notes go below the end marker.
//! Transit Mage {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, you may search your library for an artifact card with mana value 4 or
//! 5, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TransitMage
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                mana_value_at_least(4),
                mana_value_at_most(5),
            ]),
            Found::RevealToHand,
        ),
    ))])
    .card();
