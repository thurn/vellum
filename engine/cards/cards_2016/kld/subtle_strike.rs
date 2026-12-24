// Generated from the card store by `just card header`: notes go below the end marker.
//! Subtle Strike {1}{B}
//! Instant
//!
//! Choose one or both —
//! • Target creature gets -1/-1 until end of turn.
//! • Put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 9a0529419e32, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SubtleStrike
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
