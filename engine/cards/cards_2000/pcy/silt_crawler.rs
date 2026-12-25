// Generated from the card store by `just card header`: notes go below the end marker.
//! Silt Crawler {2}{G}
//! Creature — Beast, 3/3
//!
//! When this creature enters, tap all lands you control.
// End of the generated card header.
// Provisional (unread 8a38c30e70b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SiltCrawler
    .abilities(&[when_enters(&Effect::Tap(permanents(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ]))))])
    .card();
