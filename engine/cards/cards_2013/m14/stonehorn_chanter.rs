// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonehorn Chanter {5}{W}
//! Creature — Rhino Cleric, 4/4
//!
//! {5}{W}: This creature gains vigilance and lifelink until end of turn. (Attacking doesn't cause
//! it to tap. Damage dealt by it also causes you to gain that much life.)
// End of the generated card header.
// Phase draft 39451347196b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StonehornChanter
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(
                Keywords::VIGILANCE.union(Keywords::LIFELINK),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
