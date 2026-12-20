// Generated from the card store by `just card header`: notes go below the end marker.
//! Boon of Safety {W}
//! Instant
//!
//! Put a shield counter on target creature. (If it would be dealt damage or destroyed, remove a
//! shield counter from it instead.)
//! Scry 1.
// End of the generated card header.
// Phase draft abf27aaf091b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoonOfSafety
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::Shield, 1),
            scry(you(), 1),
        ]))])
    .card();
