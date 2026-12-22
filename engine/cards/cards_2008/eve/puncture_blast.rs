// Generated from the card store by `just card header`: notes go below the end marker.
//! Puncture Blast {2}{R}
//! Instant
//!
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! Puncture Blast deals 3 damage to any target.
// End of the generated card header.
// Phase draft 2fac6cc23e51: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PunctureBlast
    .keywords(Keywords::WITHER)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
