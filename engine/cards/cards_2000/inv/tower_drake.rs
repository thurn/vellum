// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower Drake {2}{U}
//! Creature — Drake, 2/1
//!
//! Flying
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft f5de9667fafb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerDrake
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
