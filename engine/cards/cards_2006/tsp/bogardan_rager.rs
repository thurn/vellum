// Generated from the card store by `just card header`: notes go below the end marker.
//! Bogardan Rager {5}{R}
//! Creature — Elemental, 3/4
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, target creature gets +4/+0 until end of turn.
// End of the generated card header.
// Phase draft f4bab0763c77: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogardanRager
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
