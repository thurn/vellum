// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Gate Oracle {2}{U}
//! Creature — Human Wizard, 1/3
//!
//! When this creature enters, look at the top two cards of your library. Put one of them into your
//! hand and the other on the bottom of your library.
// End of the generated card header.
// Provisional (unread 9f985096f3eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaGateOracle
    .abilities(&[when_enters(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(2),
        take: taken_into_hand(1),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Any),
    })])
    .card();
