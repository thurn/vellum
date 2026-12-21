// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Memories {2}{U}{U}{U}
//! Sorcery
//!
//! Look at the top seven cards of your library. Put two of them into your hand and the rest into
//! your graveyard.
// End of the generated card header.
// Phase draft 3427e2cad87b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncestralMemories
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        7,
        &Choose {
            count: 2,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::Hand { reveal: false },
        },
        LibraryRest::Graveyard,
    ))])
    .card();
