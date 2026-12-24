// Generated from the card store by `just card header`: notes go below the end marker.
//! Mockingbird, Bobbi Morse {3}{W}
//! Legendary Creature — Human Hero, 3/3
//!
//! Whenever Mockingbird is dealt damage, put a +1/+1 counter on her. (She must survive the damage
//! to get the counter.)
// End of the generated card header.
// Provisional (unread 3ff2dafc90bd, rulings, ui): `just set debt` says what is left to settle.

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
