// Generated from the card store by `just card header`: notes go below the end marker.
//! Ranger's Firebrand {R}
//! Sorcery
//!
//! Ranger's Firebrand deals 2 damage to any target. The Ring tempts you.
// End of the generated card header.
// Phase draft c492917d46ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RangersFirebrand
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            ring_tempts(you()),
        ]))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
