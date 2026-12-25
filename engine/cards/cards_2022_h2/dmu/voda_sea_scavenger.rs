// Generated from the card store by `just card header`: notes go below the end marker.
//! Voda Sea Scavenger {2}{U}
//! Creature — Merfolk Rogue, 3/2
//!
//! Domain — When this creature enters, look at the top X cards of your library, where X is the
//! number of basic land types among lands you control. You may put one of those cards on top of
//! your library. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DOMAIN: Amount = Amount::Distinct(
    Quality::BasicLandType,
    &permanents(Filter::All(&[land(), yours()])),
);

pub static CARD: CardDef = Printed::VodaSeaScavenger
    .abilities(&[when_enters(&dig_up_to_top(
                you(),
                DOMAIN,
                Taken::None,
                1,
                LibraryRest::Bottom(LibraryOrder::Random),
            ))
        .where_x()
        .domain()])
    .card();
