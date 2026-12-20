// Generated from the card store by `just card header`: notes go below the end marker.
//! Rites of Reaping {4}{B}{G}
//! Sorcery
//!
//! Target creature gets +3/+3 until end of turn. Another target creature gets -3/-3 until end of
//! turn.
// End of the generated card header.
// Phase draft 9289023fb93e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RitesOfReaping
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
