// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Delver {G}
//! Creature — Merfolk Warrior, 1/1
//!
//! {3}{G}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft f7c258b33165: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
