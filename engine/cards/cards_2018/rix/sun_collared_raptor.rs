// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun-Collared Raptor {1}{R}
//! Creature — Dinosaur, 1/2
//!
//! Trample
//! {2}{R}: This creature gets +3/+0 until end of turn.
// End of the generated card header.
// Phase draft 37425c464082: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunCollaredRaptor
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
