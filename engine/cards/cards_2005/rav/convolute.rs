// Generated from the card store by `just card header`: notes go below the end marker.
//! Convolute {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {4}.
// End of the generated card header.
// Phase draft ad5b4a7c486d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Convolute
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{4}")))])
    .card();
