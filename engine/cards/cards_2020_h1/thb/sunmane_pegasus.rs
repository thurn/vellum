// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunmane Pegasus {3}{W}
//! Creature — Pegasus, 2/3
//!
//! Flying
//! {1}{W}: This creature gains vigilance and lifelink until end of turn. (Attacking doesn't cause
//! it to tap. Damage dealt by it also causes you to gain that much life.)
// End of the generated card header.
// Provisional (unread ee4517bf5478, rulings, ui): `just set debt` says what is left to settle.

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
