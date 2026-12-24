// Generated from the card store by `just card header`: notes go below the end marker.
//! Free from Flesh {R}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. Put two oil counters on it.
// End of the generated card header.
// Provisional (unread 81df4279d554, rulings, ui): `just set debt` says what is left to settle.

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
