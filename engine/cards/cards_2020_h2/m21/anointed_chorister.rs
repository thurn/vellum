// Generated from the card store by `just card header`: notes go below the end marker.
//! Anointed Chorister {W}
//! Creature — Human Cleric, 1/1
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! {4}{W}: This creature gets +3/+3 until end of turn.
// End of the generated card header.
// Phase draft 34d1d8e7ef6b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnointedChorister
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
