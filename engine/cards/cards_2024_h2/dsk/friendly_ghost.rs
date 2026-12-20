// Generated from the card store by `just card header`: notes go below the end marker.
//! Friendly Ghost {3}{W}
//! Creature — Spirit, 2/4
//!
//! Flying
//! When this creature enters, target creature gets +2/+4 until end of turn.
// End of the generated card header.
// Phase draft e37495b97d7a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FriendlyGhost
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 4)],
            Duration::EndOfTurn,
        ))])
    .card();
