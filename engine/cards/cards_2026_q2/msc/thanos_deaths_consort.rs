// Generated from the card store by `just card header`: notes go below the end marker.
//! Thanos, Death's Consort {2}{B}{B}
//! Legendary Creature — Eternal Villain, 3/3
//!
//! Lifelink
//! Whenever another creature dies, put a +1/+1 counter on Thanos.
// End of the generated card header.
// Provisional (unread 873ef6aabfae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThanosDeathsConsort
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
