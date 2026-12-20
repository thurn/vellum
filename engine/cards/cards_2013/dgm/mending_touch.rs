// Generated from the card store by `just card header`: notes go below the end marker.
//! Mending Touch {G}
//! Instant
//!
//! Regenerate target creature.
// End of the generated card header.
// Phase draft fa2b9065e143: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MendingTouch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&regenerate(target()))])
    .card();
