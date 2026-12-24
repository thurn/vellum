// Generated from the card store by `just card header`: notes go below the end marker.
//! Narrow Escape {2}{W}
//! Instant
//!
//! Return target permanent you control to its owner's hand. You gain 4 life.
// End of the generated card header.
// Provisional (unread edbb5a26a142, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NarrowEscape
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Whose(&Players::You),
        ))
        .effect(&sequence(&[return_to_hand(target()), gain_life(you(), 4)]))])
    .card();
