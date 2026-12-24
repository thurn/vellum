// Generated from the card store by `just card header`: notes go below the end marker.
//! Augur of Bolas {1}{U}
//! Creature — Merfolk Wizard, 1/3
//!
//! When this creature enters, look at the top three cards of your library. You may reveal an
//! instant or sorcery card from among them and put it into your hand. Put the rest on the bottom of
//! your library in any order.
// End of the generated card header.
// Provisional (unread 6845acad758e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AugurOfBolas
    .abilities(&[when_enters(&dig(
        you(),
        3,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Types(Types::INSTANT),
            Filter::Types(Types::SORCERY),
        ]))),
        LibraryOrder::Any,
    ))])
    .card();
