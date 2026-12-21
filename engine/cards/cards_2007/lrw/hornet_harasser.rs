// Generated from the card store by `just card header`: notes go below the end marker.
//! Hornet Harasser {2}{B}{B}
//! Creature — Goblin Shaman, 2/2
//!
//! When this creature dies, target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Phase draft b641dad51a6a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HornetHarasser
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
