// Generated from the card store by `just card header`: notes go below the end marker.
//! Rebuild {2}{U}
//! Instant
//!
//! Return all artifacts to their owners' hands.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 5d52a35927e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rebuild
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::Types(Types::ARTIFACT)))),
        Ability::cycling(mana("{2}")),
    ])
    .card();
