// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodbond Vampire {2}{B}{B}
//! Creature — Vampire Shaman Ally, 3/3
//!
//! Whenever you gain life, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 8dfe9783d58e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodbondVampire
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
