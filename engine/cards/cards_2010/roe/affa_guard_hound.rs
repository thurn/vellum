// Generated from the card store by `just card header`: notes go below the end marker.
//! Affa Guard Hound {2}{W}
//! Creature — Dog, 2/2
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, target creature gets +0/+3 until end of turn.
// End of the generated card header.
// Phase draft ee9b140cfee7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AffaGuardHound
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(0, 3)],
            Duration::EndOfTurn,
        ))])
    .card();
