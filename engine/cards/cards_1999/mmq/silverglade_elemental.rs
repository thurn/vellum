// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverglade Elemental {4}{G}
//! Creature — Elemental, 4/4
//!
//! When this creature enters, you may search your library for a Forest card, put that card onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 9fd78745c6f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilvergladeElemental
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::Subtype(Subtype::Forest),
            Found::ThatCardOntoBattlefield,
        ),
    ))])
    .card();
