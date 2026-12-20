// Generated from the card store by `just card header`: notes go below the end marker.
//! Fully Grown {2}{G}
//! Instant
//!
//! Target creature gets +3/+3 until end of turn. Put a trample counter on it.
// End of the generated card header.
// Phase draft 9828e2f6357f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FullyGrown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            add_counters(target(), CounterKind::Trample, 1),
        ]))])
    .card();
