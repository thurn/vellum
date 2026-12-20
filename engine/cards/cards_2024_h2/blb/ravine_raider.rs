// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravine Raider {B}
//! Creature — Lizard Rogue, 1/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! {1}{B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft dc1a6fc35f7a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavineRaider
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
