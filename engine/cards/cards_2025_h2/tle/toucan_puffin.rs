// Generated from the card store by `just card header`: notes go below the end marker.
//! Toucan-Puffin {2}{W}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, target creature you control gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft df4a026f3a3f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToucanPuffin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
