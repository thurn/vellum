// Generated from the card store by `just card header`: notes go below the end marker.
//! Shu Defender {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! Whenever this creature blocks, it gets +0/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 91bad942871b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShuDefender
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&modify(
        this(),
        &[Modification::ModifyPt(0, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
