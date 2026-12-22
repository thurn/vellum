// Generated from the card store by `just card header`: notes go below the end marker.
//! Seeds of Strength {G}{W}
//! Instant
//!
//! Target creature gets +1/+1 until end of turn.
//! Target creature gets +1/+1 until end of turn.
//! Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 66c412009992: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeedsOfStrength
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::creature(),
            TargetSpec::creature(),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(2),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
