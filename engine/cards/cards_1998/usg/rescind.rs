// Generated from the card store by `just card header`: notes go below the end marker.
//! Rescind {1}{U}{U}
//! Instant
//!
//! Return target permanent to its owner's hand.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 6d99ec798544: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rescind
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();
