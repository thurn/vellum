// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadeye Quartermaster {3}{U}
//! Creature — Human Pirate, 2/2
//!
//! When this creature enters, you may search your library for an Equipment or Vehicle card, reveal
//! it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread f69b7e499e06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadeyeQuartermaster
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::Subtype(Subtype::Vehicle),
            ]),
            Found::RevealToHand,
        ),
    ))])
    .card();
