// Generated from the card store by `just card header`: notes go below the end marker.
//! Almighty Brushwagg {G}
//! Creature — Brushwagg, 1/1
//!
//! Trample
//! {3}{G}: This creature gets +3/+3 until end of turn.
// End of the generated card header.
// Phase draft d9d878a716e1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlmightyBrushwagg
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
