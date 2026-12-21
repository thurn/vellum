// Generated from the card store by `just card header`: notes go below the end marker.
//! Schismotivate {1}{U}{R}
//! Instant
//!
//! Target creature gets +4/+0 until end of turn. Another target creature gets -4/-0 until end of
//! turn.
// End of the generated card header.
// Phase draft 20b2fe52d75e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Schismotivate
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(4, 0)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::ModifyPt(-4, 0)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
