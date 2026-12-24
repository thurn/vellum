// Generated from the card store by `just card header`: notes go below the end marker.
//! Cartographer's Survey {3}{G}
//! Sorcery
//!
//! Look at the top seven cards of your library. Put up to two land cards from among them onto the
//! battlefield tapped. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (unread 3a3364aa2f55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CartographersSurvey
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        7,
        &Choose {
            count: 2,
            up_to: true,
            filter: Filter::Types(Types::LAND),
            to: PutTo::Battlefield { tapped: true },
        },
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .card();
