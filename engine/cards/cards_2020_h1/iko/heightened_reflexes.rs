// Generated from the card store by `just card header`: notes go below the end marker.
//! Heightened Reflexes {R}
//! Instant
//!
//! Target creature gets +1/+0 until end of turn. Put a first strike counter on it.
// End of the generated card header.
// Provisional (unread 99cec8031c11, rulings, ui): `just set debt` says what is left to settle.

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
