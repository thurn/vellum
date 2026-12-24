// Generated from the card store by `just card header`: notes go below the end marker.
//! Hornet Harasser {2}{B}{B}
//! Creature — Goblin Shaman, 2/2
//!
//! When this creature dies, target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread b641dad51a6a, rulings, ui): `just set debt` says what is left to settle.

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
