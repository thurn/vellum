// Generated from the card store by `just card header`: notes go below the end marker.
//! Furnace Spirit {2}{R}
//! Creature — Spirit, 1/1
//!
//! Haste
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 0e823cd199ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurnaceSpirit
    .keywords(Keywords::HASTE)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
