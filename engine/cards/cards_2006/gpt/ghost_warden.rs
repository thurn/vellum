// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost Warden {1}{W}
//! Creature — Spirit, 1/1
//!
//! {T}: Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 1d2adf8d6d2b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostWarden
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
