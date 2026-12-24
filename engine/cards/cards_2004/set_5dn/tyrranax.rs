// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrranax {4}{G}{G}
//! Creature — Dinosaur Beast, 5/4
//!
//! {1}{G}: This creature gets -1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread f9da42658b4d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tyrranax
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(-1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
