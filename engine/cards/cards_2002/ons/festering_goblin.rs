// Generated from the card store by `just card header`: notes go below the end marker.
//! Festering Goblin {B}
//! Creature — Zombie Goblin, 1/1
//!
//! When this creature dies, target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Phase draft 8322804e1929: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FesteringGoblin
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
