// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnivorous Moss-Beast {4}{G}{G}
//! Creature — Plant Elemental Beast, 4/5
//!
//! {5}{G}{G}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 40ccbbdc3ba8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarnivorousMossBeast
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{G}{G}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
