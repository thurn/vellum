// Generated from the card store by `just card header`: notes go below the end marker.
//! Foxfire Oak {5}{G}
//! Creature — Treefolk Shaman, 3/6
//!
//! {R/G}{R/G}{R/G}: This creature gets +3/+0 until end of turn.
// End of the generated card header.
// Phase draft 747017273092: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoxfireOak
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R/G}{R/G}{R/G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
