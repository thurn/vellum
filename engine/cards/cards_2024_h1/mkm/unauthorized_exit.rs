// Generated from the card store by `just card header`: notes go below the end marker.
//! Unauthorized Exit {1}{U}
//! Instant
//!
//! Return target nonland permanent to its owner's hand. Surveil 1. (Look at the top card of your
//! library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 058d3e876e2f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnauthorizedExit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[return_to_hand(target()), surveil(you(), 1)]))])
    .card();
