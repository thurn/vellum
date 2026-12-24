// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonewood Invoker {1}{G}
//! Creature — Elf Mutant, 2/2
//!
//! {7}{G}: This creature gets +5/+5 until end of turn.
// End of the generated card header.
// Provisional (unread 524a818f8c19, rulings, ui): `just set debt` says what is left to settle.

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
