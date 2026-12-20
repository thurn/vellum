// Generated from the card store by `just card header`: notes go below the end marker.
//! Neutralize {1}{U}{U}
//! Instant
//!
//! Counter target spell.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft dc34f7962596: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Neutralize
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();
