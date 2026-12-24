// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortress Cyclops {3}{R}{W}
//! Creature — Cyclops Soldier, 3/3
//!
//! Whenever this creature attacks, it gets +3/+0 until end of turn.
//! Whenever this creature blocks, it gets +0/+3 until end of turn.
// End of the generated card header.
// Provisional (unread 8cc2337015e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FortressCyclops
    .abilities(&[
        whenever_attacks(&modify(
            this(),
            &[Modification::ModifyPt(3, 0)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::BLOCKS).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
