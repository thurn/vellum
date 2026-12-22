// Generated from the card store by `just card header`: notes go below the end marker.
//! Vapor Snag {U}
//! Instant
//!
//! Return target creature to its owner's hand. Its controller loses 1 life.
// End of the generated card header.
// Phase draft 7ef5c63bcb3e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VaporSnag
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            lose_life(controller_of(target()), 1),
        ]))])
    .card();
