// Generated from the card store by `just card header`: notes go below the end marker.
//! Eclipsed Kithkin {G/W}{G/W}
//! Creature — Kithkin Scout, 2/1
//!
//! When this creature enters, look at the top four cards of your library. You may reveal a Kithkin,
//! Forest, or Plains card from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (unread 1f8c9f97e4b8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EclipsedKithkin
    .abilities(&[when_enters(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Kithkin),
            Filter::Subtype(Subtype::Forest),
            Filter::Subtype(Subtype::Plains),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
