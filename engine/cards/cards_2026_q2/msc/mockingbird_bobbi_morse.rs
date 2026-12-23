// Generated from the card store by `just card header`: notes go below the end marker.
//! Mockingbird, Bobbi Morse {3}{W}
//! Legendary Creature — Human Hero, 3/3
//!
//! Whenever Mockingbird is dealt damage, put a +1/+1 counter on her. (She must survive the damage
//! to get the counter.)
// End of the generated card header.
// Phase draft 3ff2dafc90bd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MockingbirdBobbiMorse
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
