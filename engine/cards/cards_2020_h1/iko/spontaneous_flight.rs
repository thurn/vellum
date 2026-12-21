// Generated from the card store by `just card header`: notes go below the end marker.
//! Spontaneous Flight {2}{W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. Put a flying counter on it.
// End of the generated card header.
// Phase draft 7a04496ef2f1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpontaneousFlight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            add_counters(target(), CounterKind::Flying, 1),
        ]))])
    .card();
