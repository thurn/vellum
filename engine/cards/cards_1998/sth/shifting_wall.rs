// Generated from the card store by `just card header`: notes go below the end marker.
//! Shifting Wall {X}
//! Artifact Creature — Wall, 0/0
//!
//! Defender (This creature can't attack.)
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Phase draft 2d23cfb87b40: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShiftingWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::X,
    ))])
    .card();
