// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontier Seeker {1}{W}
//! Creature — Human Scout, 2/1
//!
//! When this creature enters, look at the top five cards of your library. You may reveal a Mount
//! creature card or a Plains card from among them and put it into your hand. Put the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrontierSeeker
    .abilities(&[when_enters(&dig(
        you(),
        5,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Mount),
            ]),
            Filter::Subtype(Subtype::Plains),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
