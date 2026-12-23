// Generated from the card store by `just card header`: notes go below the end marker.
//! Sazh's Chocobo {G}
//! Creature — Bird, 0/1
//!
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SazhsChocobo
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .landfall()
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
