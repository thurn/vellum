// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonewood Invoker {1}{G}
//! Creature — Elf Mutant, 2/2
//!
//! {7}{G}: This creature gets +5/+5 until end of turn.
// End of the generated card header.
// Phase draft 524a818f8c19: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StonewoodInvoker
    .abilities(&[
        Ability::activated(Cost::mana(mana("{7}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(5, 5)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
