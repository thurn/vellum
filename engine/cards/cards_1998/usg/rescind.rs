// Generated from the card store by `just card header`: notes go below the end marker.
//! Rescind {1}{U}{U}
//! Instant
//!
//! Return target permanent to its owner's hand.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 6d99ec798544, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rescind
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();
