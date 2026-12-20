// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavalry Drillmaster {1}{W}
//! Creature — Human Knight, 2/1
//!
//! When this creature enters, target creature gets +2/+0 and gains first strike until end of turn.
//! (It deals combat damage before creatures without first strike.)
// End of the generated card header.
// Phase draft 49f15205de75: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavalryDrillmaster
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
