// Generated from the card store by `just card header`: notes go below the end marker.
//! Pilgrim's Eye {3}
//! Artifact Creature — Thopter, 1/1
//!
//! Flying
//! When this creature enters, you may search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread b89a46112913, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PilgrimsEye
    .keywords(Keywords::FLYING)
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
