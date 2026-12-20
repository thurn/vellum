// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Coralsmith {2}{U}
//! Creature — Merfolk, 2/3
//!
//! {1}: This creature gets +1/-1 until end of turn.
//! When this creature dies, scry 2.
// End of the generated card header.
// Phase draft f3f4df62c936: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
