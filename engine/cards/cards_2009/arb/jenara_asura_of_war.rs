// Generated from the card store by `just card header`: notes go below the end marker.
//! Jenara, Asura of War {G}{W}{U}
//! Legendary Creature — Angel, 3/3
//!
//! Flying
//! {1}{W}: Put a +1/+1 counter on Jenara.
// End of the generated card header.
// Provisional (unread ab103e86bc9d, rulings, ui): `just set debt` says what is left to settle.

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
