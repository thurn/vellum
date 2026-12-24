// Generated from the card store by `just card header`: notes go below the end marker.
//! Civic Wayfinder {2}{G}
//! Creature — Elf Druid Warrior, 2/2
//!
//! When this creature enters, you may search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread f4889cb73eec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CivicWayfinder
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
