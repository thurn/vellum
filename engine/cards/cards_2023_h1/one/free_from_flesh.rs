// Generated from the card store by `just card header`: notes go below the end marker.
//! Free from Flesh {R}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. Put two oil counters on it.
// End of the generated card header.
// Phase draft 81df4279d554: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreeFromFlesh
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            add_counters(target(), CounterKind::Oil, 2),
        ]))])
    .card();
