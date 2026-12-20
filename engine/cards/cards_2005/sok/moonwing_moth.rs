// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonwing Moth {1}{W}{W}
//! Creature — Insect, 2/1
//!
//! Flying
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft dc7935cf34d2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonwingMoth
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
