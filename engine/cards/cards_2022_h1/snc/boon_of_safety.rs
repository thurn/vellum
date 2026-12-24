// Generated from the card store by `just card header`: notes go below the end marker.
//! Boon of Safety {W}
//! Instant
//!
//! Put a shield counter on target creature. (If it would be dealt damage or destroyed, remove a
//! shield counter from it instead.)
//! Scry 1.
// End of the generated card header.
// Provisional (unread abf27aaf091b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoonOfSafety
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::Shield, 1),
            scry(you(), 1),
        ]))])
    .card();
