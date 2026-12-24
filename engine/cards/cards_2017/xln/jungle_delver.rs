// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Delver {G}
//! Creature — Merfolk Warrior, 1/1
//!
//! {3}{G}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread f7c258b33165, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JungleDelver
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{G}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
