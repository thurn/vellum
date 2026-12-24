// Generated from the card store by `just card header`: notes go below the end marker.
//! Festering Goblin {B}
//! Creature — Zombie Goblin, 1/1
//!
//! When this creature dies, target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 8322804e1929, rulings, ui): `just set debt` says what is left to settle.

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
