// Generated from the card store by `just card header`: notes go below the end marker.
//! Yeva's Forcemage {2}{G}
//! Creature — Elf Shaman, 2/2
//!
//! When this creature enters, target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft f923e066d6b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YevasForcemage
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
