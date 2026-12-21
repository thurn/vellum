// Generated from the card store by `just card header`: notes go below the end marker.
//! Voyage's End {1}{U}
//! Instant
//!
//! Return target creature to its owner's hand. Scry 1. (Look at the top card of your library. You
//! may put that card on the bottom.)
// End of the generated card header.
// Phase draft 55046ba40052: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoyagesEnd
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[return_to_hand(target()), scry(you(), 1)]))])
    .card();
