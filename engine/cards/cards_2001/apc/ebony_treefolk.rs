// Generated from the card store by `just card header`: notes go below the end marker.
//! Ebony Treefolk {1}{B}{G}
//! Creature — Treefolk, 3/3
//!
//! {B}{G}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft d55765c60406: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EbonyTreefolk
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
