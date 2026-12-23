// Generated from the card store by `just card header`: notes go below the end marker.
//! Gerrard's Command {G}{W}
//! Instant
//!
//! Untap target creature. It gets +3/+3 until end of turn.
// End of the generated card header.
// Phase draft 1783eec957f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GerrardsCommand
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
