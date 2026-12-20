// Generated from the card store by `just card header`: notes go below the end marker.
//! Martial Glory {R}{W}
//! Instant
//!
//! Target creature gets +3/+0 until end of turn.
//! Target creature gets +0/+3 until end of turn.
// End of the generated card header.
// Phase draft 751841ff9a61: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartialGlory
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 0)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::ModifyPt(0, 3)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
