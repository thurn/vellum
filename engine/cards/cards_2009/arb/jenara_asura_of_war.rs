// Generated from the card store by `just card header`: notes go below the end marker.
//! Jenara, Asura of War {G}{W}{U}
//! Legendary Creature — Angel, 3/3
//!
//! Flying
//! {1}{W}: Put a +1/+1 counter on Jenara.
// End of the generated card header.
// Phase draft ab103e86bc9d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JenaraAsuraOfWar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
