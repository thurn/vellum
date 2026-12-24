// Generated from the card store by `just card header`: notes go below the end marker.
//! Royal Trooper {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! Whenever this creature blocks, it gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread e121dd896f49, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoyalTrooper
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
