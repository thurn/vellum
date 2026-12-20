// Generated from the card store by `just card header`: notes go below the end marker.
//! Bone Pit Brute {4}{R}{R}
//! Creature — Cyclops, 4/5
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, target creature gets +4/+0 until end of turn.
// End of the generated card header.
// Phase draft f7584f504e50: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BonePitBrute
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
