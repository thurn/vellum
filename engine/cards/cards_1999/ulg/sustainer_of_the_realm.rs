// Generated from the card store by `just card header`: notes go below the end marker.
//! Sustainer of the Realm {2}{W}{W}
//! Creature — Angel, 2/3
//!
//! Flying
//! Whenever this creature blocks, it gets +0/+2 until end of turn.
// End of the generated card header.
// Provisional (unread de332267c9bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SustainerOfTheRealm
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&modify(
        this(),
        &[Modification::ModifyPt(0, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
