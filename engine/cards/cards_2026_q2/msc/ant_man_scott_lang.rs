// Generated from the card store by `just card header`: notes go below the end marker.
//! Ant-Man, Scott Lang {1}{W}
//! Legendary Creature — Human Hero, 2/2
//!
//! {4}: Put a +1/+1 counter on Ant-Man.
// End of the generated card header.
// Phase draft 26b9d44b4236: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AntManScottLang
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
