// Generated from the card store by `just card header`: notes go below the end marker.
//! Eclipsed Flamekin {1}{U/R}{U/R}
//! Creature — Elemental Scout, 1/4
//!
//! When this creature enters, look at the top four cards of your library. You may reveal an
//! Elemental, Island, or Mountain card from among them and put it into your hand. Put the rest on
//! the bottom of your library in a random order.
// End of the generated card header.
// Provisional (unread 51a9eeec2ce0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EclipsedFlamekin
    .abilities(&[when_enters(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Elemental),
            Filter::Subtype(Subtype::Island),
            Filter::Subtype(Subtype::Mountain),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
