// Generated from the card store by `just card header`: notes go below the end marker.
//! Inundate {3}{U}{U}{U}
//! Sorcery
//!
//! Return all nonblue creatures to their owners' hands.
// End of the generated card header.
// Provisional (unread 7b125e331743, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Inundate
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Colors(Colors::BLUE)),
        ])))),
    ])
    .card();
