// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower Geist {3}{U}
//! Creature — Spirit, 2/2
//!
//! Flying
//! When this creature enters, look at the top two cards of your library. Put one of them into your
//! hand and the other into your graveyard.
// End of the generated card header.
// Phase draft 4fe365a9ffd4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerGeist
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&dig_choose(
        you(),
        2,
        &Choose {
            count: 1,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::Hand { reveal: false },
        },
        LibraryRest::Graveyard,
    ))])
    .card();
