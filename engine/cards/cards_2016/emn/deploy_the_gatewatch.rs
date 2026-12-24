// Generated from the card store by `just card header`: notes go below the end marker.
//! Deploy the Gatewatch {4}{W}{W}
//! Sorcery
//!
//! Look at the top seven cards of your library. Put up to two planeswalker cards from among them
//! onto the battlefield. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (unread 4bf21480317a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeployTheGatewatch
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        7,
        &Choose {
            count: 2,
            up_to: true,
            filter: Filter::Types(Types::PLANESWALKER),
            to: PutTo::Battlefield { tapped: false },
        },
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .card();
