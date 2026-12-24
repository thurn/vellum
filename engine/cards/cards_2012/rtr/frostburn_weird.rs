// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostburn Weird {U/R}{U/R}
//! Creature — Weird, 1/4
//!
//! {U/R}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Phase draft 1905f81323f8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostburnWeird
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U/R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
