// Generated from the card store by `just card header`: notes go below the end marker.
//! Keening Banshee {2}{B}{B}
//! Creature — Spirit, 2/2
//!
//! Flying
//! When this creature enters, target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Phase draft d01f4a3ac062: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeningBanshee
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
