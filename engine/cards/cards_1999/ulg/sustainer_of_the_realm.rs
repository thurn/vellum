// Generated from the card store by `just card header`: notes go below the end marker.
//! Sustainer of the Realm {2}{W}{W}
//! Creature — Angel, 2/3
//!
//! Flying
//! Whenever this creature blocks, it gets +0/+2 until end of turn.
// End of the generated card header.
// Phase draft de332267c9bb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SustainerOfTheRealm
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&modify(
        this(),
        &[Modification::ModifyPt(0, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
