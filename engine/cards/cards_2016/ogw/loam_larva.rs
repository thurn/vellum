// Generated from the card store by `just card header`: notes go below the end marker.
//! Loam Larva {1}{G}
//! Creature — Insect, 1/3
//!
//! When this creature enters, you may search your library for a basic land card, reveal it, then
//! shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread 1465e6fdc17a, rulings, ui): `just set debt` says what is left to settle.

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
