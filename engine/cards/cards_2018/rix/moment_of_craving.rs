// Generated from the card store by `just card header`: notes go below the end marker.
//! Moment of Craving {1}{B}
//! Instant
//!
//! Target creature gets -2/-2 until end of turn. You gain 2 life.
// End of the generated card header.
// Phase draft 595f4de834b6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MomentOfCraving
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            gain_life(you(), 2),
        ]))])
    .card();
