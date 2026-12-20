// Generated from the card store by `just card header`: notes go below the end marker.
//! Strategic Planning {1}{U}
//! Sorcery
//!
//! Look at the top three cards of your library. Put one of them into your hand and the rest into
//! your graveyard.
// End of the generated card header.
// Phase draft c5251d2d80ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrategicPlanning
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        3,
        &Choose {
            count: 1,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::Hand { reveal: false },
        },
        LibraryRest::Graveyard,
    ))])
    .card();
