// Generated from the card store by `just card header`: notes go below the end marker.
//! Courageous Outrider {3}{W}
//! Creature — Human Scout, 3/4
//!
//! When this creature enters, look at the top four cards of your library. You may reveal a Human
//! card from among them and put it into your hand. Put the rest on the bottom of your library in
//! any order.
// End of the generated card header.
// Provisional (unread b42c7a72c196, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CourageousOutrider
    .abilities(&[when_enters(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::Subtype(Subtype::Human))),
        LibraryOrder::Any,
    ))])
    .card();
