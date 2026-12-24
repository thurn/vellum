// Generated from the card store by `just card header`: notes go below the end marker.
//! Sledding Otter-Penguin {2}{W}
//! Creature — Otter Bird, 2/3
//!
//! {3}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread c9647ac4bf27, rulings, ui): `just set debt` says what is left to settle.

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
