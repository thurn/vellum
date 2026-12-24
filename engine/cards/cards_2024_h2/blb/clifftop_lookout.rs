// Generated from the card store by `just card header`: notes go below the end marker.
//! Clifftop Lookout {2}{G}
//! Creature — Frog Scout, 1/2
//!
//! Reach
//! When this creature enters, reveal cards from the top of your library until you reveal a land
//! card. Put that card onto the battlefield tapped and the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClifftopLookout
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&reveal_until_then(
        you(),
        land(),
        &Revealed {
            found: PutTo::Battlefield { tapped: true },
            rest: LibraryRest::Bottom(LibraryOrder::Random),
            matches: 1,
        },
    ))])
    .card();
