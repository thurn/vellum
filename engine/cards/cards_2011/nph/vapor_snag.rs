// Generated from the card store by `just card header`: notes go below the end marker.
//! Vapor Snag {U}
//! Instant
//!
//! Return target creature to its owner's hand. Its controller loses 1 life.
// End of the generated card header.
// Provisional (unread 7ef5c63bcb3e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VaporSnag
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            lose_life(controller_of(target()), 1),
        ]))])
    .card();
