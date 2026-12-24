// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Berserker {1}{R}
//! Creature — Dwarf Berserker, 1/1
//!
//! Whenever this creature becomes blocked, it gets +3/+0 and gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 74d4d59a3f38, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenBerserker
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
