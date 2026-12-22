// Generated from the card store by `just card header`: notes go below the end marker.
//! Force Spike {U}
//! Instant
//!
//! Counter target spell unless its controller pays {1}.
// End of the generated card header.
// Phase draft 4442413add55: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForceSpike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{1}")))])
    .card();
