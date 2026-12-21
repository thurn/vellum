// Generated from the card store by `just card header`: notes go below the end marker.
//! Sultai Soothsayer {2}{B}{G}{U}
//! Creature — Snake Shaman, 2/5
//!
//! When this creature enters, look at the top four cards of your library. Put one of them into your
//! hand and the rest into your graveyard.
// End of the generated card header.
// Phase draft 3750536b63ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SultaiSoothsayer
    .abilities(&[when_enters(&dig_choose(
        you(),
        4,
        &Choose {
            count: 1,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::Hand { reveal: false },
        },
        LibraryRest::Graveyard,
    ))])
    .card();
