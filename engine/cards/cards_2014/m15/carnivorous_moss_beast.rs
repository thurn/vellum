// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnivorous Moss-Beast {4}{G}{G}
//! Creature — Plant Elemental Beast, 4/5
//!
//! {5}{G}{G}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 40ccbbdc3ba8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
