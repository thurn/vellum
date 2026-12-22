// Generated from the card store by `just card header`: notes go below the end marker.
//! Mabel's Mettle {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. Up to one other target creature gets +1/+1 until
//! end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MabelsMettle
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::up_to_one(TargetKind::Permanent, creature()).distinct(),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
