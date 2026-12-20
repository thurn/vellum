// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavern Thoctar {5}{G}
//! Creature — Beast, 5/5
//!
//! {1}{R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 931a8cb5fa36: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavernThoctar
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
