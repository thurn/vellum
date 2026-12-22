// Generated from the card store by `just card header`: notes go below the end marker.
//! Blight Rot {2}{B}
//! Instant
//!
//! Put four -1/-1 counters on target creature.
// End of the generated card header.
// Phase draft edc7315d3aec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightRot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::MinusOne, 4))])
    .card();
