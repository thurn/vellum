// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Ladybug {2}{G}
//! Creature — Insect, 4/1
//!
//! Reach
//! When this creature enters, you may search your library for a basic land card, reveal it, then
//! shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread b5a892fb9b53, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantLadybug
    .keywords(Keywords::REACH)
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
