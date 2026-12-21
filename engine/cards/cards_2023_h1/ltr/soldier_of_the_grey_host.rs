// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldier of the Grey Host {3}{W}
//! Creature — Spirit Soldier, 2/2
//!
//! Flash
//! Flying
//! When this creature enters, target creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 90707309d02a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoldierOfTheGreyHost
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
