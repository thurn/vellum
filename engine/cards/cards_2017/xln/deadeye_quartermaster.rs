// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadeye Quartermaster {3}{U}
//! Creature — Human Pirate, 2/2
//!
//! When this creature enters, you may search your library for an Equipment or Vehicle card, reveal
//! it, put it into your hand, then shuffle.
// End of the generated card header.
// Phase draft f69b7e499e06: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
