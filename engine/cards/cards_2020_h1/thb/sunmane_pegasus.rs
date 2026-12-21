// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunmane Pegasus {3}{W}
//! Creature — Pegasus, 2/3
//!
//! Flying
//! {1}{W}: This creature gains vigilance and lifelink until end of turn. (Attacking doesn't cause
//! it to tap. Damage dealt by it also causes you to gain that much life.)
// End of the generated card header.
// Phase draft ee4517bf5478: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunmanePegasus
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(
                Keywords::VIGILANCE.union(Keywords::LIFELINK),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
