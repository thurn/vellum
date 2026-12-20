// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Finality {2}{B}
//! Instant
//!
//! Target creature gets -2/-2 until end of turn. Scry 1. (Look at the top card of your library. You
//! may put that card on the bottom.)
// End of the generated card header.
// Phase draft 3f72e2b10476: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruelFinality
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            scry(you(), 1),
        ]))])
    .card();
