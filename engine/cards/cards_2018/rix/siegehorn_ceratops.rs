// Generated from the card store by `just card header`: notes go below the end marker.
//! Siegehorn Ceratops {G}{W}
//! Creature — Dinosaur, 2/2
//!
//! Enrage — Whenever this creature is dealt damage, put two +1/+1 counters on it. (It must survive
//! the damage to get the counters.)
// End of the generated card header.
// Provisional (unread 8aa31bb801a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SiegehornCeratops
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .effect(&add_counters(this(), CounterKind::PlusOne, 2))])
    .card();
