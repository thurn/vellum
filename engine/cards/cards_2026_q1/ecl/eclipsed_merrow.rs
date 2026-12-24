// Generated from the card store by `just card header`: notes go below the end marker.
//! Eclipsed Merrow {W/U}{W/U}{W/U}
//! Creature — Merfolk Scout, 2/3
//!
//! When this creature enters, look at the top four cards of your library. You may reveal a Merfolk,
//! Plains, or Island card from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (unread bf57e2c3c322, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EclipsedMerrow
    .abilities(&[when_enters(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Merfolk),
            Filter::Subtype(Subtype::Plains),
            Filter::Subtype(Subtype::Island),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
