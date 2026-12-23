// Generated from the card store by `just card header`: notes go below the end marker.
//! Azula Always Lies {1}{B}
//! Instant — Lesson
//!
//! Choose one or both —
//! • Target creature gets -1/-1 until end of turn.
//! • Put a +1/+1 counter on target creature.
// End of the generated card header.
// Phase draft cb993e207625: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzulaAlwaysLies
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(-1, -1)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 1),
                &[TargetSpec::creature()],
            ),
        ],
    ))])
    .card();
