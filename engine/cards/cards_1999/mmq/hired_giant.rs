// Generated from the card store by `just card header`: notes go below the end marker.
//! Hired Giant {3}{R}
//! Creature — Giant, 4/4
//!
//! When this creature enters, each other player may search their library for a land card and put
//! that card onto the battlefield. Then each player who searched their library this way shuffles.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiredGiant
    .abilities(&[when_enters(&for_each_player(
        Players::EachOther(&Players::You),
        &may(
            that_player(),
            &search(
                that_player(),
                Filter::Types(Types::LAND),
                Found::OntoBattlefield,
            ),
        ),
    ))])
    .card();
