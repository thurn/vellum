// Generated from the card store by `just card header`: notes go below the end marker.
//! Battleflight Eagle {4}{W}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, target creature gets +2/+2 and gains flying until end of turn.
// End of the generated card header.
// Phase draft 5c967e294dbe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleflightEagle
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
