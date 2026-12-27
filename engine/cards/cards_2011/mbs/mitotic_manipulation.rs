// Generated from the card store by `just card header`: notes go below the end marker.
//! Mitotic Manipulation {1}{U}{U}
//! Sorcery
//!
//! Look at the top seven cards of your library. You may put one of those cards onto the battlefield
//! if it has the same name as a permanent. Put the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NAMESAKE: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::SameNameAs(&permanents(Filter::Any)),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

pub static CARD: CardDef = Printed::MitoticManipulation
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        7,
        Taken::Choose(&NAMESAKE),
        LibraryOrder::Any,
    ))])
    .card();
