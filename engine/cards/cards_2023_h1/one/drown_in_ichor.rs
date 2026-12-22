// Generated from the card store by `just card header`: notes go below the end marker.
//! Drown in Ichor {1}{B}
//! Sorcery
//!
//! Target creature gets -4/-4 until end of turn. Proliferate. (Choose any number of permanents
//! and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Phase draft 87b579833d49: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrownInIchor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-4, -4)],
                Duration::EndOfTurn,
            ),
            Effect::Proliferate,
        ]))])
    .card();
