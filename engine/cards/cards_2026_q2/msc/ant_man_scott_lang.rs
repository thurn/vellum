// Generated from the card store by `just card header`: notes go below the end marker.
//! Ant-Man, Scott Lang {1}{W}
//! Legendary Creature — Human Hero, 2/2
//!
//! {4}: Put a +1/+1 counter on Ant-Man.
// End of the generated card header.
// Provisional (unread 26b9d44b4236, rulings, ui): `just set debt` says what is left to settle.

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
