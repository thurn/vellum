// Generated from the card store by `just card header`: notes go below the end marker.
//! Crenellated Wall {4}
//! Artifact Creature — Wall, 0/4
//!
//! Defender (This creature can't attack.)
//! {T}: Target creature gets +0/+4 until end of turn.
// End of the generated card header.
// Phase draft 9093f3947bc7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrenellatedWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(0, 4)],
            Duration::EndOfTurn,
        ))])
    .card();
