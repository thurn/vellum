// Generated from the card store by `just card header`: notes go below the end marker.
//! Shu Defender {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! Whenever this creature blocks, it gets +0/+2 until end of turn.
// End of the generated card header.
// Phase draft 91bad942871b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShuDefender
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&modify(
        this(),
        &[Modification::ModifyPt(0, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
