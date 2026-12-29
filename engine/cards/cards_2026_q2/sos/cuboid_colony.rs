// Generated from the card store by `just card header`: notes go below the end marker.
//! Cuboid Colony {G}{U}
//! Creature — Insect, 1/1
//!
//! Flash
//! Flying, trample
//! Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this
//! creature's power or toughness, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CuboidColony
    .keywords(
        Keywords::FLASH
            .union(Keywords::FLYING)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[Ability::increment()])
    .card();
