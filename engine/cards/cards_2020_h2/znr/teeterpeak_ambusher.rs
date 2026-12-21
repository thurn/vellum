// Generated from the card store by `just card header`: notes go below the end marker.
//! Teeterpeak Ambusher {1}{R}
//! Creature — Goblin Warrior, 1/3
//!
//! {2}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 6b9b47274152: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeeterpeakAmbusher
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
