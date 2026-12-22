// Generated from the card store by `just card header`: notes go below the end marker.
//! Miscalculation {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {2}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft a1b26897eb30: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Miscalculation
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{2}"))),
        Ability::cycling(mana("{2}")),
    ])
    .card();
