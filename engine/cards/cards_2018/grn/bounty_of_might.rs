// Generated from the card store by `just card header`: notes go below the end marker.
//! Bounty of Might {4}{G}{G}
//! Instant
//!
//! Target creature gets +3/+3 until end of turn.
//! Target creature gets +3/+3 until end of turn.
//! Target creature gets +3/+3 until end of turn.
// End of the generated card header.
// Phase draft bfba629322b6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BountyOfMight
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::creature(),
            TargetSpec::creature(),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(2),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
