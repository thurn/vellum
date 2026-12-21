// Generated from the card store by `just card header`: notes go below the end marker.
//! Ingenious Skaab {2}{U}
//! Creature — Zombie Horror, 2/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! {U}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Phase draft 8384e3db9b6d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IngeniousSkaab
    .abilities(&[
        Ability::prowess(),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
