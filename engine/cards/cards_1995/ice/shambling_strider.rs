// Generated from the card store by `just card header`: notes go below the end marker.
//! Shambling Strider {4}{G}{G}
//! Creature — Yeti, 5/5
//!
//! {R}{G}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Phase draft 256a7b3feada: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamblingStrider
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
