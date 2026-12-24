// Generated from the card store by `just card header`: notes go below the end marker.
//! Skalla Wolf {3}{G}{G}
//! Creature — Wolf Spirit, 3/3
//!
//! When this creature enters, look at the top five cards of your library. You may reveal a green
//! card from among them and put it into your hand. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (unread 65a215ffa16f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkallaWolf
    .abilities(&[when_enters(&dig(
        you(),
        5,
        Taken::Choose(&may_reveal_into_hand(Filter::Colors(Colors::GREEN))),
        LibraryOrder::Random,
    ))])
    .card();
