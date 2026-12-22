// Generated from the card store by `just card header`: notes go below the end marker.
//! Loam Larva {1}{G}
//! Creature — Insect, 1/3
//!
//! When this creature enters, you may search your library for a basic land card, reveal it, then
//! shuffle and put that card on top.
// End of the generated card header.
// Phase draft 1465e6fdc17a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoamLarva
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealOnTopAfterShuffle,
        ),
    ))])
    .card();
