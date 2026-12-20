// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravel-Hide Goblin {1}{R}
//! Creature — Goblin Shaman, 2/1
//!
//! {3}{G}: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 3ace13577571: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravelHideGoblin
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
