// Generated from the card store by `just card header`: notes go below the end marker.
//! Gurmag Nightwatch {2/B}{2/G}{2/U}
//! Creature — Human Ranger, 3/3
//!
//! When this creature enters, look at the top three cards of your library. You may put one of those
//! cards back on top of your library. Put the rest into your graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GurmagNightwatch
    .abilities(&[when_enters(&dig_up_to_top(
        you(),
        Amount::Fixed(3),
        Taken::None,
        1,
        LibraryRest::Graveyard,
    ))])
    .card();
