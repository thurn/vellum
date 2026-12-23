// Generated from the card store by `just card header`: notes go below the end marker.
//! Heightened Reflexes {R}
//! Instant
//!
//! Target creature gets +1/+0 until end of turn. Put a first strike counter on it.
// End of the generated card header.
// Phase draft 99cec8031c11: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeightenedReflexes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            add_counters(target(), CounterKind::FirstStrike, 1),
        ]))])
    .card();
