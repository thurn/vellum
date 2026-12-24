// Generated from the card store by `just card header`: notes go below the end marker.
//! Shifting Wall {X}
//! Artifact Creature — Wall, 0/0
//!
//! Defender (This creature can't attack.)
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 2d23cfb87b40, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShiftingWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::X,
    ))])
    .card();
