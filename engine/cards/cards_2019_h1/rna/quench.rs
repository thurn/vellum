// Generated from the card store by `just card header`: notes go below the end marker.
//! Quench {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {2}.
// End of the generated card header.
// Phase draft 107b8b8def15: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Quench
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{2}")))])
    .card();
