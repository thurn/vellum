// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion of the Perished {B}
//! Creature — Zombie, 1/1
//!
//! Whenever another Zombie you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 076611a1512a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ChampionOfThePerished
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
