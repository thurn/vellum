// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Unicorn {2}{W}
//! Creature — Unicorn, 3/2
//!
//! Whenever you gain life, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread f359536e2946, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialUnicorn
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
