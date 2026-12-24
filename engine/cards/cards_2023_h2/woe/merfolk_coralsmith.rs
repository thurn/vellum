// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Coralsmith {2}{U}
//! Creature — Merfolk, 2/3
//!
//! {1}: This creature gets +1/-1 until end of turn.
//! When this creature dies, scry 2.
// End of the generated card header.
// Provisional (unread f3f4df62c936, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkCoralsmith
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DIES).effect(&scry(you(), 2)),
    ])
    .card();
