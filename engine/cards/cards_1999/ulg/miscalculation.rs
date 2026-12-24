// Generated from the card store by `just card header`: notes go below the end marker.
//! Miscalculation {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {2}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread a1b26897eb30, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Miscalculation
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{2}"))),
        Ability::cycling(mana("{2}")),
    ])
    .card();
