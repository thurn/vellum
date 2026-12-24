// Generated from the card store by `just card header`: notes go below the end marker.
//! Fungusaur {3}{G}
//! Creature — Fungus Dinosaur, 2/2
//!
//! Whenever this creature is dealt damage, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread b593da09ac94, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fungusaur
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
