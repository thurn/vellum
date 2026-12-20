// Generated from the card store by `just card header`: notes go below the end marker.
//! Dirtwater Wraith {3}{B}
//! Creature — Wraith, 1/3
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! {B}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft d869fb13256b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DirtwaterWraith
    .keywords(Keywords::SWAMPWALK)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
