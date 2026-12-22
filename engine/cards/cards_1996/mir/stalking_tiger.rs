// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalking Tiger {3}{G}
//! Creature — Cat, 3/3
//!
//! This creature can't be blocked by more than one creature.
// End of the generated card header.
// Phase draft 3dbf01cef556: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StalkingTiger
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::AtMost(1),
    ))])
    .card();
