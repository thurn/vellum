// Generated from the card store by `just card header`: notes go below the end marker.
//! Sledding Otter-Penguin {2}{W}
//! Creature — Otter Bird, 2/3
//!
//! {3}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft c9647ac4bf27: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SleddingOtterPenguin
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
