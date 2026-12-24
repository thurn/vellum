// Generated from the card store by `just card header`: notes go below the end marker.
//! Borderland Ranger {2}{G}
//! Creature — Human Scout Ranger, 2/2
//!
//! When this creature enters, you may search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 8e98c8b0f210, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorderlandRanger
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        ),
    ))])
    .card();
