// Generated from the card store by `just card header`: notes go below the end marker.
//! Knucklebone Witch {B}
//! Creature — Goblin Shaman, 1/1
//!
//! Whenever a Goblin you control is put into a graveyard from the battlefield, you may put a +1/+1
//! counter on this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Goblin),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KnuckleboneWitch
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))])
    .card();
