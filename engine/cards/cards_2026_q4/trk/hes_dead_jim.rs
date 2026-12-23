// Generated from the card store by `just card header`: notes go below the end marker.
//! He's Dead, Jim {3}{B}
//! Instant
//!
//! Destroy target creature. Surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
// End of the generated card header.
// Phase draft 34282a3b2063: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HesDeadJim
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), surveil(you(), 1)]))])
    .card();
